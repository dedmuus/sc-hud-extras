//! Star map places (name, system position, services) from the player's own Star Citizen
//! install. Everything here only reads `Data.p4k`; nothing is written to the game folder.
//!
//! Sources inside the archive:
//! - `Data\ObjectContainers\PU\system\<system>\<system>system.socpak`: the system's object
//!   container tree. Each `<Child>` has a position relative to its parent and, for places on
//!   the star map, a `starMapRecord` id. Planets and moons have their own `.socpak` whose
//!   tree holds their stations and outposts.
//! - `Data\Game2.dcb` (DataCore): the `StarMapObject` records, with the localisation key of
//!   the name and the amenities (for example "Vehicle Services": refuel, repair, rearm).
//! - `Data\Localization\english\global.ini`: display names.

use std::collections::{HashMap, HashSet};
use std::path::Path;

use serde::{Deserialize, Serialize};
use starbreaker_datacore::Database;
use starbreaker_p4k::{MappedP4k, P4kArchive};

/// "Vehicle Services" in `StarMapAmenityTypes`: refuel, repair and rearm.
const VEHICLE_SERVICES: &str = "1178cca7-dd66-4b9d-a22f-5515710a5f9e";

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MapData {
    /// Identifies the game build the data came from (size and date of `Data.p4k`).
    pub build: String,
    pub places: Vec<MapPlace>,
    /// Ships with cargo grids, for the hold plan.
    #[serde(default)]
    pub ships: Vec<ShipHold>,
}

/// A ship's cargo grids, in 1 SCU cells (1.25 m).
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ShipHold {
    /// The entity class, as telemetry names the ship (for example "MISC_Hull_A").
    pub class: String,
    pub name: String,
    pub racks: Vec<Rack>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Rack {
    pub length: u32,
    pub width: u32,
    pub height: u32,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MapPlace {
    pub name: String,
    pub system: String,
    /// Metres, in the system's frame. Rotations of parent containers are ignored, which is
    /// off by at most the parent's size: fine for comparing distances between places.
    pub pos: [f64; 3],
    /// Refuel, repair and rearm.
    pub services: bool,
}

#[derive(Debug)]
pub struct Error(pub String);

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Error {}

fn err(context: &str, e: impl std::fmt::Display) -> Error {
    Error(format!("{context}: {e}"))
}

/// A stamp for the install: extraction runs again when it changes (a patch).
pub fn build_stamp(p4k: &Path) -> Result<String, Error> {
    let meta = std::fs::metadata(p4k).map_err(|e| err("Data.p4k", e))?;
    let modified = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_secs());
    Ok(format!("{}-{modified}", meta.len()))
}

/// Reads every star map place from `Data.p4k`. Takes a few seconds.
pub fn extract(p4k_path: &Path) -> Result<MapData, Error> {
    let build = build_stamp(p4k_path)?;
    let p4k = MappedP4k::open(p4k_path).map_err(|e| err("open Data.p4k", e))?;

    let names = read(&p4k, r"Data\Localization\english\global.ini")
        .map(|b| parse_ini(&String::from_utf8_lossy(&b)))
        .unwrap_or_default();

    let dcb = read(&p4k, r"Data\Game2.dcb").or_else(|_| read(&p4k, r"Data\Game.dcb"))?;
    let db = Database::from_bytes(&dcb).map_err(|e| err("DataCore", e))?;
    let mut records: HashMap<String, Record> = HashMap::new();
    for record in db.records_by_type_name("StarMapObject").filter(|r| db.is_main_record(r)) {
        let Ok(json) = starbreaker_datacore::export::to_json(&db, record) else { continue };
        if let Some((id, rec)) = parse_record(&json) {
            records.insert(id, rec);
        }
    }

    let mut places = Vec::new();
    let mut seen = HashSet::new();
    for system_file in system_files(&p4k) {
        let system = system_name(&system_file);
        let mut found = Vec::new();
        walk_socpak(&p4k, &system_file, [0.0; 3], &mut found, &mut HashSet::new(), 0);
        for child in found {
            if !seen.insert(child.record.clone()) {
                continue;
            }
            let Some(rec) = records.get(&child.record) else { continue };
            let Some(name) = display_name(&rec.name_key, &names) else { continue };
            places.push(MapPlace { name, system: system.clone(), pos: child.pos, services: rec.services });
        }
    }
    if places.is_empty() {
        return Err(Error("no star map places found (game files changed?)".into()));
    }
    let ships = ship_holds(&db, &names);
    Ok(MapData { build, places, ships })
}

/// Ships and their cargo grids: ship entity → loadout entries → `*CargoGrid*` entities →
/// their InventoryContainer's inside size.
fn ship_holds(db: &Database, names: &HashMap<String, String>) -> Vec<ShipHold> {
    // Grid sizes by container file stem ("misc_hull_a_cargogrid").
    let mut sizes: HashMap<String, Rack> = HashMap::new();
    for record in db.records_by_type_name("InventoryContainer").filter(|r| db.is_main_record(r)) {
        let file = db.resolve_string(record.file_name_offset).to_ascii_lowercase();
        if !file.contains("cargogrid") {
            continue;
        }
        let Ok(json) = starbreaker_datacore::export::to_json(db, record) else { continue };
        if let (Some(stem), Some(rack)) = (file_stem(&file), container_rack(&json)) {
            sizes.insert(stem, rack);
        }
    }
    // Cargo grid entities and ships.
    let mut grids: HashMap<String, Rack> = HashMap::new();
    let mut ships: Vec<(String, serde_json::Value)> = Vec::new();
    for record in db.records_by_type_name("EntityClassDefinition").filter(|r| db.is_main_record(r)) {
        let file = db.resolve_string(record.file_name_offset).to_ascii_lowercase();
        let class = db.resolve_string2(record.name_offset).rsplit('.').next().unwrap_or_default().to_owned();
        let is_grid = class.to_ascii_lowercase().contains("cargogrid");
        let is_ship = file.contains("/spaceships/") || file.contains("/groundvehicles/");
        if !is_grid && !is_ship {
            continue;
        }
        let Ok(json) = starbreaker_datacore::export::to_json(db, record) else { continue };
        let Ok(value) = serde_json::from_slice::<serde_json::Value>(&json) else { continue };
        if is_grid {
            if let Some(rack) = grid_entity_rack(&value, &sizes) {
                grids.insert(class.to_ascii_lowercase(), rack);
            }
        } else {
            ships.push((class, value));
        }
    }
    let mut out = Vec::new();
    for (class, value) in ships {
        let mut entries = Vec::new();
        loadout_classes(&value, &mut entries);
        let racks: Vec<Rack> = entries.iter().filter_map(|e| grids.get(&e.to_ascii_lowercase()).cloned()).collect();
        if racks.is_empty() {
            continue;
        }
        let name = find_str(&value, "Name")
            .and_then(|key| display_name(key, names))
            .unwrap_or_else(|| class.replace('_', " "));
        out.push(ShipHold { class, name, racks });
    }
    out
}

fn file_stem(path: &str) -> Option<String> {
    let name = path.rsplit(['/', '\\']).next()?;
    Some(name.trim_end_matches(".json").trim_end_matches(".xml").to_owned())
}

/// A grid's size in cells, from an InventoryContainer record. Only open grids for 1 SCU crates
/// and up (1.25 m cells).
fn container_rack(json: &[u8]) -> Option<Rack> {
    let v: serde_json::Value = serde_json::from_slice(json).ok()?;
    let value = v.get("_RecordValue_")?;
    let kind = value.get("inventoryType")?;
    if kind.get("_Type_")?.as_str()? != "InventoryOpenContainerType" {
        return None;
    }
    let dims = value.get("interiorDimensions")?;
    let cells = |axis: &str| -> Option<u32> {
        let metres = dims.get(axis)?.as_f64()?;
        let n = (metres / 1.25).floor();
        (n >= 1.0).then_some(n as u32)
    };
    Some(Rack { length: cells("y")?, width: cells("x")?, height: cells("z")? })
}

/// The grid size of a cargo grid entity, through its inventory container component.
fn grid_entity_rack(value: &serde_json::Value, sizes: &HashMap<String, Rack>) -> Option<Rack> {
    let mut found = None;
    visit(value, &mut |v| {
        if found.is_none() && v.get("_Type_").and_then(|t| t.as_str()) == Some("SCItemInventoryContainerComponentParams") {
            let path = v.get("containerParams").and_then(|p| p.as_str()).unwrap_or_default().to_ascii_lowercase();
            found = file_stem(&path).and_then(|s| sizes.get(&s).cloned());
        }
    });
    found
}

/// Every `entityClassName` in a ship's default loadout, nested loadouts included.
fn loadout_classes(value: &serde_json::Value, out: &mut Vec<String>) {
    visit(value, &mut |v| {
        if let Some(name) = v.get("entityClassName").and_then(|n| n.as_str()) {
            if !name.is_empty() {
                out.push(name.to_owned());
            }
        }
    });
}

fn visit(value: &serde_json::Value, f: &mut impl FnMut(&serde_json::Value)) {
    match value {
        serde_json::Value::Object(map) => {
            f(value);
            for v in map.values() {
                visit(v, f);
            }
        }
        serde_json::Value::Array(items) => items.iter().for_each(|v| visit(v, f)),
        _ => {}
    }
}

/// The first string under `key` in the vehicle's localisation block.
fn find_str<'a>(value: &'a serde_json::Value, key: &str) -> Option<&'a str> {
    let mut out = None;
    find_loc(value, key, &mut out);
    out
}

fn find_loc<'a>(value: &'a serde_json::Value, key: &str, out: &mut Option<&'a str>) {
    if out.is_some() {
        return;
    }
    match value {
        serde_json::Value::Object(map) => {
            if map.get("_Type_").and_then(|t| t.as_str()) == Some("SCItemLocalization") {
                *out = map.get(key).and_then(|n| n.as_str());
                return;
            }
            map.values().for_each(|v| find_loc(v, key, out));
        }
        serde_json::Value::Array(items) => items.iter().for_each(|v| find_loc(v, key, out)),
        _ => {}
    }
}

fn read(p4k: &MappedP4k, path: &str) -> Result<Vec<u8>, Error> {
    let entry = p4k.entry_case_insensitive(path).ok_or_else(|| Error(format!("{path} not found")))?;
    p4k.read(entry).map_err(|e| err(path, e))
}

/// `Data\ObjectContainers\PU\system\<s>\<s>system.socpak` for every system.
fn system_files(p4k: &MappedP4k) -> Vec<String> {
    p4k.entries()
        .iter()
        .map(|e| e.name.replace('/', "\\"))
        .filter(|name| {
            let lower = name.to_ascii_lowercase();
            lower.starts_with(r"data\objectcontainers\pu\system\") && lower.ends_with("system.socpak") && lower.matches('\\').count() == 5
        })
        .collect()
}

/// "stanton" from `...\stanton\stantonsystem.socpak`, capitalised.
fn system_name(path: &str) -> String {
    let dir = path.rsplit('\\').nth(1).unwrap_or_default();
    let mut c = dir.chars();
    c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
}

struct Record {
    name_key: String,
    services: bool,
}

fn parse_record(json: &[u8]) -> Option<(String, Record)> {
    let v: serde_json::Value = serde_json::from_slice(json).ok()?;
    let id = v.get("_RecordId_")?.as_str()?.to_ascii_lowercase();
    let value = v.get("_RecordValue_")?;
    let name_key = value.get("name")?.as_str()?.to_owned();
    let services = value
        .get("amenities")
        .and_then(|a| a.as_array())
        .is_some_and(|a| a.iter().any(|x| x.get("_RecordId_").and_then(|i| i.as_str()) == Some(VEHICLE_SERVICES)));
    Some((id, Record { name_key, services }))
}

/// `key=value` lines of `global.ini`. Keys are matched without case.
pub fn parse_ini(text: &str) -> HashMap<String, String> {
    text.lines()
        .filter_map(|line| line.split_once('='))
        .map(|(k, v)| (k.trim().trim_start_matches('\u{feff}').to_ascii_lowercase(), v.trim().to_owned()))
        .collect()
}

/// The display name for `@Key`, or None for placeholders.
fn display_name(key: &str, names: &HashMap<String, String>) -> Option<String> {
    let key = key.strip_prefix('@').unwrap_or(key);
    if key.is_empty() || key.starts_with("LOC_") {
        return None;
    }
    let name = names.get(&key.to_ascii_lowercase())?;
    (!name.is_empty() && !name.starts_with('@')).then(|| name.clone())
}

#[derive(Debug, PartialEq)]
pub struct Found {
    pub record: String,
    pub pos: [f64; 3],
    /// An external `.socpak` for planets and moons, whose own tree holds more places.
    pub inner: Option<String>,
}

fn walk_socpak(p4k: &MappedP4k, path: &str, base: [f64; 3], out: &mut Vec<Found>, visited: &mut HashSet<String>, depth: u8) {
    if depth > 4 || !visited.insert(path.to_ascii_lowercase()) {
        return;
    }
    let Ok(bytes) = read(p4k, path) else { return };
    let Ok(archive) = P4kArchive::from_bytes(&bytes) else { return };
    let stem = path.rsplit('\\').next().unwrap_or_default().trim_end_matches(".socpak");
    let manifest = format!("{stem}.xml");
    let Some(entry) = archive.entries().iter().find(|e| e.name.eq_ignore_ascii_case(&manifest)) else { return };
    let Ok(xml) = archive.read(entry) else { return };
    let mut found = Vec::new();
    manifest_places(&String::from_utf8_lossy(&xml), base, &mut found);
    for f in found {
        if let Some(inner) = &f.inner {
            walk_socpak(p4k, inner, f.pos, out, visited, depth + 1);
        }
        out.push(f);
    }
}

/// Places in one container manifest (`<ObjectContainer>` XML), positions added up from `base`.
pub fn manifest_places(xml: &str, base: [f64; 3], out: &mut Vec<Found>) {
    let Ok(doc) = roxmltree::Document::parse(xml) else { return };
    walk(doc.root_element(), base, out);
}

fn walk(node: roxmltree::Node, base: [f64; 3], out: &mut Vec<Found>) {
    for child in node.children().filter(|n| n.is_element()) {
        match child.tag_name().name() {
            "ChildObjectContainers" => walk(child, base, out),
            "Child" => {
                let pos = add(base, parse_vec(child.attribute("pos").unwrap_or("0,0,0")));
                if let Some(record) = child.attribute("starMapRecord") {
                    let orbiting = child.attribute("class") == Some("OrbitingObjectContainer");
                    let inner = (orbiting && child.attribute("external") == Some("1"))
                        .then(|| child.attribute("name").map(|n| n.replace('/', "\\")))
                        .flatten();
                    out.push(Found { record: record.to_ascii_lowercase(), pos, inner });
                }
                walk(child, pos, out);
            }
            _ => {}
        }
    }
}

fn parse_vec(s: &str) -> [f64; 3] {
    let mut v = [0.0; 3];
    for (slot, part) in v.iter_mut().zip(s.split(',')) {
        *slot = part.trim().parse().unwrap_or(0.0);
    }
    v
}

fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manifest_positions_add_up() {
        let xml = r#"<ObjectContainer name="sys"><ChildObjectContainers>
          <Child external="1" name="Data/objectcontainers/pu/system/s/star.socpak" class="OrbitingObjectContainer" pos="0,0,0" starMapRecord="AAA">
            <InstanceMetadata/>
            <ChildObjectContainers>
              <Child external="1" name="Data/objectcontainers/pu/system/s/s4.socpak" class="OrbitingObjectContainer" pos="100,200,0" starMapRecord="BBB">
                <ChildObjectContainers>
                  <Child external="1" name="Data/x/station.socpak" class="LocationObjectContainer" pos="1,2,3" starMapRecord="CCC"/>
                  <Child external="1" name="Data/x/debris.socpak" class="LocationObjectContainer" pos="5,5,5"/>
                </ChildObjectContainers>
              </Child>
            </ChildObjectContainers>
          </Child>
        </ChildObjectContainers></ObjectContainer>"#;
        let mut found = Vec::new();
        manifest_places(xml, [0.0; 3], &mut found);
        assert_eq!(found.len(), 3, "the container without a star map record is skipped");
        assert_eq!(found[1].record, "bbb");
        assert_eq!(found[1].inner.as_deref(), Some(r"Data\objectcontainers\pu\system\s\s4.socpak"));
        assert_eq!(found[2].pos, [101.0, 202.0, 3.0]);
        assert_eq!(found[2].inner, None, "stations aren't opened");
    }

    #[test]
    fn cargo_grids_from_datacore() {
        let container = br#"{"_RecordValue_":{"interiorDimensions":{"x":2.5,"y":5.0,"z":2.5},"inventoryType":{"_Type_":"InventoryOpenContainerType"}}}"#;
        let rack = container_rack(container).unwrap();
        assert_eq!((rack.length, rack.width, rack.height), (4, 2, 2));
        let closed = br#"{"_RecordValue_":{"interiorDimensions":{"x":4,"y":6,"z":2},"inventoryType":{"_Type_":"InventoryClosedContainerType"}}}"#;
        assert!(container_rack(closed).is_none());
        let sizes = HashMap::from([("misc_hull_a_cargogrid".to_owned(), rack.clone())]);
        let grid: serde_json::Value = serde_json::from_str(r#"{"Components":[{"_Type_":"SCItemInventoryContainerComponentParams","containerParams":"file://./records/inventorycontainers/cargogrid/misc_hull_a_cargogrid.json"}]}"#).unwrap();
        assert_eq!(grid_entity_rack(&grid, &sizes), Some(rack));
        let ship: serde_json::Value = serde_json::from_str(r#"{"Components":[{"_Type_":"SCItemLocalization","Name":"@vehicle_NameMISC_Hull_A"},{"entries":[{"entityClassName":"MISC_Hull_A_CargoPlate","loadout":{"entries":[{"entityClassName":"MISC_Hull_A_CargoGrid"}]}}]}]}"#).unwrap();
        let mut classes = Vec::new();
        loadout_classes(&ship, &mut classes);
        assert_eq!(classes, ["MISC_Hull_A_CargoPlate", "MISC_Hull_A_CargoGrid"]);
        assert_eq!(find_str(&ship, "Name"), Some("@vehicle_NameMISC_Hull_A"));
    }

    #[test]
    fn names_and_services_from_datacore() {
        let json = br#"{"_RecordId_":"233238EE-adeb","_RecordValue_":{"name":"@Stanton4_Transfer","amenities":[{"_RecordId_":"1178cca7-dd66-4b9d-a22f-5515710a5f9e"}]}}"#;
        let (id, rec) = parse_record(json).unwrap();
        assert_eq!(id, "233238ee-adeb");
        assert!(rec.services);
        let names = parse_ini("\u{feff}Stanton4_Transfer=Port Tressler\nLOC_EMPTY=\n");
        assert_eq!(display_name(&rec.name_key, &names).as_deref(), Some("Port Tressler"));
        assert_eq!(display_name("@LOC_UNINITIALIZED", &names), None);
        assert_eq!(system_name(r"Data\ObjectContainers\PU\system\stanton\stantonsystem.socpak"), "Stanton");
    }
}
