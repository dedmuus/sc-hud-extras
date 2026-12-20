// SPDX-FileCopyrightText: Cloud Imperium Games
//
// SPDX-License-Identifier: LicenseRef-StarCitizen-Developer-Terms

import { createPanel, type PanelHandle, type PanelCallbacks } from "../panel";
import { colors, alpha, fontMono } from "../../theme";
import type { TelemetryFrame, WeaponState, Countermeasures, WeaponsSettings } from "../../types";
import type { FrameSource } from "../../stores/frame-source";
import { fitCanvasDPR } from "../widgets/hidpi";
import { fieldText } from "../../fields";

/**
 * Weapons — EICAS style.
 * Canvas-painted vertical status list with colored squares,
 * banner bar for preset, weapon rows with PWR/RDY/SET indicators,
 * countermeasure quantities, and settings flags.
 */

// `field` is the catalog field that gives the ON/OFF text. The catalog leaves out the convergence distance.
const SETTINGS_ITEMS: { key: keyof WeaponsSettings; label: string; field?: string }[] = [
  { key: "fallback_convergence_distance", label: "CONVERGENCE" },
  { key: "magnified_ui", label: "MAG UI", field: "wpn_magnified" },
  { key: "precision_lines", label: "PRECISION", field: "wpn_prec_lines" },
  { key: "staggered_fire", label: "STAGGER", field: "wpn_stagger" },
  { key: "use_lag_pips", label: "LAG PIP", field: "wpn_lag_pip" },
  { key: "use_single_pips", label: "SNGL PIP", field: "wpn_single_pip" },
  { key: "use_fading_pips", label: "FADE PIP", field: "wpn_pip_fade" },
  { key: "gimbals_locked", label: "GIMBAL LOCK", field: "wpn_gimbal" },
];

// Minimal canvas height; grows dynamically based on weapon/cm count
const MIN_CANVAS_H = 120;

export function createVehicleWeaponsModule(frameSource: FrameSource, callbacks?: PanelCallbacks): PanelHandle {
  let currentWidth = 280;
  const nameWidthCache = new Map<string, number>();

  const wrap = document.createElement("div");
  wrap.className = "instr-block";
  const canvas = document.createElement("canvas");
  canvas.width = 280;
  canvas.height = MIN_CANVAS_H;
  canvas.style.width = "100%";
  canvas.className = "block";
  wrap.appendChild(canvas);
  const ctx = canvas.getContext("2d")!;

  const ro = new ResizeObserver((entries) => {
    const rw = entries[0]?.contentRect.width;
    if (rw && rw > 0) currentWidth = rw | 0;
  });
  ro.observe(canvas);

  const panel = createPanel(
    { id: "vehicle-weapons", title: "Weapons", size: "md", disabledOverlay: "NO FLIGHT DATA" },
    (_container: HTMLElement, frame: TelemetryFrame) => {
      const w = frame.weapons;
      const v = frame.vehicle;

      if (!v.state.name) {
        panel.setDisabled(true);
        return;
      }
      panel.setDisabled(false);

      // ── Compute required height ──
      const pad = 8;
      const bannerH = 20;
      const sectionGap = 6;
      const labelH = 14;
      const weaponLineH = 16;
      const cmLineH = 16;
      const settingLineH = 14;

      const weaponCount = w.weapons.length;
      const cmCount = w.countermeasures.length;
      const settingCount = SETTINGS_ITEMS.length;

      // SMS store cells: side-by-side boxes
      const cmCellH = 52;

      let totalH = pad; // top pad
      totalH += bannerH; // preset banner
      totalH += sectionGap;
      if (weaponCount > 0) {
        totalH += labelH + weaponCount * weaponLineH + sectionGap;
      }
      if (cmCount > 0) {
        totalH += labelH + cmCellH + sectionGap;
      }
      totalH += labelH + settingCount * settingLineH;
      totalH += pad; // bottom pad

      const ch = Math.max(totalH, MIN_CANVAS_H);

      // Responsive width
      const cw = Math.max(currentWidth, 120);
      if (canvas.style.height !== ch + "px") canvas.style.height = ch + "px";
      fitCanvasDPR(canvas, ctx, cw, ch);
      const c = ctx;

      c.clearRect(0, 0, cw, ch);

      // Background
      c.fillStyle = colors.glass;
      c.fillRect(0, 0, cw, ch);

      let y = 0;

      // ══ Preset banner bar ══
      c.fillStyle = alpha(colors.accent, 0.06);
      c.fillRect(0, y, cw, bannerH);
      c.strokeStyle = alpha(colors.accent, 0.15);
      c.lineWidth = 1;
      c.beginPath();
      c.moveTo(0, y + bannerH + 0.5);
      c.lineTo(cw, y + bannerH + 0.5);
      c.stroke();

      c.font = `bold 9px ${fontMono}`;
      c.fillStyle = colors.accent;
      c.textAlign = "left";
      c.textBaseline = "middle";
      c.fillText(`PRESET ${w.preset_index}`, pad, y + bannerH / 2);

      c.font = `9px ${fontMono}`;
      c.fillStyle = alpha(colors.accent, 0.60);
      c.textAlign = "right";
      c.fillText(fieldText(frame, "wpn_preset_name"), cw - pad, y + bannerH / 2);

      y += bannerH + sectionGap;

      // ══ Weapons section ══
      if (weaponCount > 0) {
        // Section label
        c.font = `bold 9px ${fontMono}`;
        c.fillStyle = alpha(colors.textPrimary, 0.55);
        c.textAlign = "left";
        c.textBaseline = "top";
        c.fillText("WEAPONS", pad, y);
        y += labelH;

        // Column headers for PWR/RDY/SET on right
        const chipW = 28;
        const chipGap = 3;
        const chipsStartX = cw - pad - (chipW * 3 + chipGap * 2);

        c.font = `bold 9px ${fontMono}`;
        c.fillStyle = alpha(colors.textPrimary, 0.20);
        c.textAlign = "center";
        c.textBaseline = "bottom";
        c.fillText("PWR", chipsStartX + chipW / 2, y - 2);
        c.fillText("RDY", chipsStartX + chipW + chipGap + chipW / 2, y - 2);
        c.fillText("SET", chipsStartX + (chipW + chipGap) * 2 + chipW / 2, y - 2);

        for (let i = 0; i < weaponCount; i++) {
          const weapon = w.weapons[i];
          const ly = y + i * weaponLineH;

          // Weapon name
          c.font = `9px ${fontMono}`;
          c.fillStyle = alpha(colors.textPrimary, 0.65);
          c.textAlign = "left";
          c.textBaseline = "middle";

          // Truncate name if needed
          const maxNameW = chipsStartX - pad - 6;
          c.font = `9px ${fontMono}`;
          const fullName = weapon.name.toUpperCase();
          let nameW = nameWidthCache.get(fullName);
          if (nameW === undefined) {
            nameW = c.measureText(fullName).width;
            nameWidthCache.set(fullName, nameW);
          }
          let name = fullName;
          if (nameW > maxNameW) {
            while (c.measureText(name).width > maxNameW && name.length > 3) {
              name = name.substring(0, name.length - 1);
            }
            if (name !== fullName) name += "\u2026";
          }

          c.fillText(name, pad, ly + weaponLineH / 2);

          // Status indicators: 3 small squares
          const flags: [boolean, string][] = [
            [weapon.is_powered, colors.nominal],
            [weapon.ready_to_fire, colors.nominal],
            [weapon.contained_in_preset, colors.accent],
          ];

          for (let f = 0; f < 3; f++) {
            const fx = chipsStartX + f * (chipW + chipGap);
            const [active, activeColor] = flags[f];
            const sqSize = 6;
            const sqX = fx + (chipW - sqSize) / 2;
            const sqY = ly + (weaponLineH - sqSize) / 2;

            c.fillStyle = active ? activeColor : alpha(colors.textPrimary, 0.10);
            c.fillRect(sqX, sqY, sqSize, sqSize);
          }

          // Subtle row divider
          if (i < weaponCount - 1) {
            c.beginPath();
            c.moveTo(pad, ly + weaponLineH - 0.5);
            c.lineTo(cw - pad, ly + weaponLineH - 0.5);
            c.strokeStyle = alpha(colors.textPrimary, 0.04);
            c.lineWidth = 1;
            c.stroke();
          }
        }

        y += weaponCount * weaponLineH + sectionGap;
      }

      // ── Separator ──
      c.beginPath();
      c.moveTo(pad, y);
      c.lineTo(cw - pad, y);
      c.strokeStyle = alpha(colors.accent, 0.08);
      c.lineWidth = 1;
      c.stroke();
      y += sectionGap;

      // ══ Countermeasures — SMS Store Cells ══
      if (cmCount > 0) {
        c.font = `bold 9px ${fontMono}`;
        c.fillStyle = alpha(colors.textPrimary, 0.55);
        c.textAlign = "left";
        c.textBaseline = "top";
        c.fillText("STORES", pad, y);
        y += labelH;

        // Draw side-by-side store cells
        const cellGap = 4;
        const totalGaps = (cmCount - 1) * cellGap;
        const cellW = (cw - pad * 2 - totalGaps) / cmCount;
        const cellH = cmCellH;
        const labelBarH = 14;

        for (let i = 0; i < cmCount; i++) {
          const cm = w.countermeasures[i];
          const cx = pad + i * (cellW + cellGap);

          // Determine color based on amount
          let storeColor: string;
          let countColor: string;
          let bgTint: string;

          if (cm.amount === 0) {
            storeColor = colors.warning;
            countColor = colors.warningBright;
            bgTint = alpha(colors.warning, 0.06);
          } else if (cm.amount <= 3) {
            storeColor = colors.accent;
            countColor = colors.accent;
            bgTint = alpha(colors.accent, 0.04);
          } else {
            storeColor = colors.nominal;
            countColor = colors.nominal;
            bgTint = alpha(colors.nominal, 0.03);
          }

          // Cell background
          c.fillStyle = bgTint;
          c.fillRect(cx, y, cellW, cellH);

          // Cell border — color-coded
          c.strokeStyle = alpha(storeColor, 0.30);
          c.lineWidth = 1;
          c.strokeRect(cx + 0.5, y + 0.5, cellW - 1, cellH - 1);

          // Top label bar
          c.fillStyle = alpha(storeColor, 0.08);
          c.fillRect(cx + 1, y + 1, cellW - 2, labelBarH);

          // Type label in bar
          c.font = `bold 10px ${fontMono}`;
          c.fillStyle = alpha(storeColor, 0.65);
          c.textAlign = "center";
          c.textBaseline = "middle";
          c.fillText(
            (cm.cm_type || `CM${i + 1}`).toUpperCase(),
            cx + cellW / 2,
            y + labelBarH / 2 + 1,
          );

          // Large count number — centered in remaining space
          const countY = y + labelBarH + (cellH - labelBarH) / 2;
          c.font = `bold 22px ${fontMono}`;
          c.fillStyle = countColor;
          c.textAlign = "center";
          c.textBaseline = "middle";
          c.fillText(String(cm.amount), cx + cellW / 2, countY);

          // EMPTY overlay if depleted
          if (cm.amount === 0) {
            c.font = `bold 9px ${fontMono}`;
            c.fillStyle = alpha(colors.warning, 0.50);
            c.textAlign = "center";
            c.textBaseline = "bottom";
            c.fillText("EMPTY", cx + cellW / 2, y + cellH - 3);
          }
        }

        y += cellH + sectionGap;

        // Separator
        c.beginPath();
        c.moveTo(pad, y);
        c.lineTo(cw - pad, y);
        c.strokeStyle = alpha(colors.accent, 0.08);
        c.lineWidth = 1;
        c.stroke();
        y += sectionGap;
      }

      // ══ Settings section ══
      c.font = `bold 9px ${fontMono}`;
      c.fillStyle = alpha(colors.textPrimary, 0.55);
      c.textAlign = "left";
      c.textBaseline = "top";
      c.fillText("SETTINGS", pad, y);
      y += labelH;

      for (let i = 0; i < settingCount; i++) {
        const item = SETTINGS_ITEMS[i];
        const active = (w.settings as Record<string, boolean>)[item.key] ?? false;
        const ly = y + i * settingLineH;

        // Status square
        const sqSize = 5;
        const sqX = pad;
        const sqY = ly + (settingLineH - sqSize) / 2;

        c.fillStyle = active
          ? alpha(colors.nominal, 0.80)
          : alpha(colors.textPrimary, 0.10);
        c.fillRect(sqX, sqY, sqSize, sqSize);

        // Label
        c.font = `10px ${fontMono}`;
        c.fillStyle = active
          ? alpha(colors.textPrimary, 0.55)
          : alpha(colors.textPrimary, 0.22);
        c.textAlign = "left";
        c.textBaseline = "middle";
        c.fillText(item.label, sqX + sqSize + 6, ly + settingLineH / 2);

        // ON/OFF text right
        c.font = `bold 9px ${fontMono}`;
        c.fillStyle = active
          ? alpha(colors.nominal, 0.65)
          : alpha(colors.textPrimary, 0.15);
        c.textAlign = "right";
        const onOff = item.field ? fieldText(frame, item.field) : active ? "ON" : "OFF";
        c.fillText(onOff, cw - pad, ly + settingLineH / 2);
      }
    },
    frameSource,
    callbacks,
  );

  panel.content.appendChild(wrap);
  return panel;
}
