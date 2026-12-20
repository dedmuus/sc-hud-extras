//! Commodity prices from UEX (community-reported, uexcorp.space), used only when the player
//! turns it on. Shows what is worth buying where the player is, and the best place to sell it.

use serde::{Deserialize, Serialize};

use crate::hauling::same_place;

/// One row of UEX `commodities_prices_all`. Unknown fields are ignored.
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct PriceRow {
    #[serde(deserialize_with = "nullable")]
    pub commodity_name: String,
    #[serde(deserialize_with = "nullable")]
    pub terminal_name: String,
    #[serde(deserialize_with = "nullable")]
    pub price_buy: f64,
    #[serde(deserialize_with = "nullable")]
    pub price_sell: f64,
}

/// A JSON null reads as the type's default.
fn nullable<'de, D, T>(de: D) -> Result<T, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de> + Default,
{
    Ok(Option::<T>::deserialize(de)?.unwrap_or_default())
}

#[derive(Debug, Deserialize)]
struct Envelope {
    status: String,
    #[serde(default, deserialize_with = "nullable")]
    data: Vec<PriceRow>,
}

/// Reads the API answer. `Err` carries the API's status (for example
/// `requests_limit_reached`).
pub fn parse(json: &str) -> Result<Vec<PriceRow>, String> {
    let envelope: Envelope = serde_json::from_str(json).map_err(|e| e.to_string())?;
    if envelope.status == "ok" {
        Ok(envelope.data)
    } else {
        Err(envelope.status)
    }
}

/// Buy here, sell there.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TradeIdea {
    pub commodity: String,
    pub buy: f64,
    pub sell_at: String,
    pub sell: f64,
    /// aUEC per SCU.
    pub margin: f64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TradeView {
    /// The terminal matched to the player's location.
    pub terminal: String,
    pub ideas: Vec<TradeIdea>,
    /// Unix ms of the prices.
    pub fetched_ms: i64,
}

/// The best trades from the terminal at the player's location, best margin first.
#[must_use]
pub fn ideas_here(rows: &[PriceRow], location: &[String], limit: usize) -> Option<TradeView> {
    // The innermost location name that matches a terminal wins.
    let terminal = location.iter().rev().find_map(|place| {
        rows.iter()
            .find(|r| r.price_buy > 0.0 && same_place(&r.terminal_name, place))
            .map(|r| r.terminal_name.clone())
    })?;
    let mut ideas: Vec<TradeIdea> = rows
        .iter()
        .filter(|r| r.terminal_name == terminal && r.price_buy > 0.0)
        .filter_map(|here| {
            let best = rows
                .iter()
                .filter(|r| r.commodity_name == here.commodity_name && r.price_sell > 0.0)
                .max_by(|a, b| a.price_sell.total_cmp(&b.price_sell))?;
            let margin = best.price_sell - here.price_buy;
            (margin > 0.0).then(|| TradeIdea {
                commodity: here.commodity_name.clone(),
                buy: here.price_buy,
                sell_at: best.terminal_name.clone(),
                sell: best.price_sell,
                margin,
            })
        })
        .collect();
    ideas.sort_by(|a, b| b.margin.total_cmp(&a.margin));
    ideas.truncate(limit);
    Some(TradeView { terminal, ideas, fetched_ms: 0 })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(commodity: &str, terminal: &str, buy: f64, sell: f64) -> PriceRow {
        PriceRow {
            commodity_name: commodity.into(),
            terminal_name: terminal.into(),
            price_buy: buy,
            price_sell: sell,
        }
    }

    #[test]
    fn reads_the_api_envelope() {
        let json = r#"{"status":"ok","data":[{"id":1,"commodity_name":"Iron","terminal_name":"TDD - Area 18","price_buy":2.5,"price_sell":0,"quality":null}]}"#;
        let rows = parse(json).unwrap();
        assert_eq!(rows[0].commodity_name, "Iron");
        assert_eq!(rows[0].price_buy, 2.5);
        assert_eq!(parse(r#"{"status":"requests_limit_reached","data":null}"#).unwrap_err(), "requests_limit_reached");
    }

    #[test]
    fn best_trades_from_here() {
        let rows = vec![
            row("Iron", "Admin - Port Tressler", 2.0, 0.0),
            row("Iron", "TDD - Area 18", 0.0, 3.5),
            row("Iron", "Admin - Everus Harbor", 0.0, 2.8),
            row("Gold", "Admin - Port Tressler", 60.0, 0.0),
            row("Gold", "TDD - Orison", 0.0, 58.0),
            row("Tin", "Admin - Port Tressler", 1.0, 0.0),
            row("Tin", "Admin - Everus Harbor", 0.0, 9.0),
        ];
        let view = ideas_here(&rows, &["Stanton".into(), "microTech".into(), "Port Tressler".into()], 5).unwrap();
        assert_eq!(view.terminal, "Admin - Port Tressler");
        let names: Vec<_> = view.ideas.iter().map(|i| i.commodity.as_str()).collect();
        assert_eq!(names, ["Tin", "Iron"], "gold would lose money");
        assert_eq!(view.ideas[1].sell_at, "TDD - Area 18");
        assert!(ideas_here(&rows, &["Stanton".into(), "Pyro".into()], 5).is_none());
    }
}
