//! Geometría de la isla (pura y probada): colocación a partir de la posición guardada, ajuste
//! magnético a bordes y centro, y conversión a fracciones del área de trabajo.
//!
//! Todo en píxeles físicos del monitor de destino; los márgenes se multiplican por su escala.
//! La posición guardada es el **centro de la isla compacta**: si está en la mitad superior, la isla
//! crece hacia abajo al expandirse; en la mitad inferior, hacia arriba (RF-ISLA-05).

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl Rect {
    pub fn center(&self) -> (f64, f64) {
        (self.x + self.w / 2.0, self.y + self.h / 2.0)
    }
    pub fn contains(&self, (px, py): (f64, f64)) -> bool {
        px >= self.x && px < self.x + self.w && py >= self.y && py < self.y + self.h
    }
}

/// Distancia al borde superior por defecto (px lógicos).
pub const TOP_MARGIN: f64 = 8.0;
/// Margen al que se pega la isla cuando se suelta cerca de un borde.
pub const EDGE_MARGIN: f64 = 8.0;
/// Distancia que activa el ajuste a un borde.
pub const SNAP_EDGE: f64 = 24.0;
/// Distancia que activa el ajuste al centro horizontal.
pub const SNAP_CENTER: f64 = 32.0;
/// Escala de las fracciones guardadas (10 000 = 100 %).
pub const FRACTION: f64 = 10_000.0;

/// ¿La isla crece hacia abajo con esta posición?
pub fn grows_down(fy: f64) -> bool {
    fy <= 0.5
}

/// Rectángulo de la isla de tamaño `(w, h)` en `work`, con el centro de la isla compacta en las
/// fracciones `center` (o arriba-centro si es `None`).
pub fn place(
    work: Rect,
    (w, h): (f64, f64),
    compact_h: f64,
    scale: f64,
    center: Option<(f64, f64)>,
) -> Rect {
    let (fx, fy) = center.unwrap_or((
        0.5,
        (TOP_MARGIN * scale + compact_h / 2.0) / work.h.max(1.0),
    ));
    let cx = work.x + fx * work.w;
    let cy = work.y + fy * work.h;
    let y = if grows_down(fy) {
        cy - compact_h / 2.0
    } else {
        cy + compact_h / 2.0 - h
    };
    clamp(
        work,
        Rect {
            x: cx - w / 2.0,
            y,
            w,
            h,
        },
    )
}

/// Mantiene el rectángulo entero dentro del área de trabajo.
pub fn clamp(work: Rect, r: Rect) -> Rect {
    let x = r.x.min(work.x + work.w - r.w).max(work.x);
    let y = r.y.min(work.y + work.h - r.h).max(work.y);
    Rect { x, y, ..r }
}

/// Ajuste magnético al soltar: bordes del área de trabajo y centro horizontal.
pub fn snap(work: Rect, r: Rect, scale: f64) -> Rect {
    let (edge, margin, center) = (SNAP_EDGE * scale, EDGE_MARGIN * scale, SNAP_CENTER * scale);
    let mut out = r;
    if (r.x - work.x).abs() < edge {
        out.x = work.x + margin;
    } else if (work.x + work.w - (r.x + r.w)).abs() < edge {
        out.x = work.x + work.w - margin - r.w;
    } else if (r.center().0 - (work.x + work.w / 2.0)).abs() < center {
        out.x = work.x + (work.w - r.w) / 2.0;
    }
    if (r.y - work.y).abs() < edge {
        out.y = work.y + margin;
    } else if (work.y + work.h - (r.y + r.h)).abs() < edge {
        out.y = work.y + work.h - margin - r.h;
    }
    clamp(work, out)
}

/// La isla compacta dentro de `r` (que puede estar expandida): arriba si `r` crece hacia abajo
/// desde ahí, abajo si crece hacia arriba (misma regla que `place`).
pub fn compact_within(work: Rect, r: Rect, compact_h: f64) -> Rect {
    let h = compact_h.min(r.h);
    let top = Rect { h, ..r };
    let (_, cy) = top.center();
    if grows_down((cy - work.y) / work.h.max(1.0)) {
        top
    } else {
        Rect {
            y: r.y + r.h - h,
            h,
            ..r
        }
    }
}

/// Centro del rectángulo compacto como fracciones (0–10 000) del área de trabajo.
pub fn to_fractions(work: Rect, compact: Rect) -> (u16, u16) {
    let (cx, cy) = compact.center();
    let f = |v: f64, origin: f64, size: f64| {
        (((v - origin) / size.max(1.0)).clamp(0.0, 1.0) * FRACTION).round() as u16
    };
    (f(cx, work.x, work.w), f(cy, work.y, work.h))
}

#[cfg(test)]
mod tests {
    use super::*;

    const WORK: Rect = Rect {
        x: 0.0,
        y: 0.0,
        w: 1920.0,
        h: 1040.0,
    };

    #[test]
    fn dragging_expanded_keeps_the_compact_anchor() {
        // Expandida arriba: la compacta es su franja superior y vuelve al mismo sitio al contraerse.
        let expanded = place(WORK, (360.0, 200.0), 44.0, 1.0, Some((0.5, 0.1)));
        let compact = compact_within(WORK, expanded, 44.0);
        assert_eq!((compact.y, compact.h), (expanded.y, 44.0));
        // Abajo de la pantalla crece hacia arriba: la compacta es la franja inferior.
        let low = Rect {
            x: 800.0,
            y: 800.0,
            w: 360.0,
            h: 200.0,
        };
        let compact = compact_within(WORK, low, 44.0);
        assert_eq!(compact.y + compact.h, low.y + low.h);
        // Compacta: no cambia.
        let c = Rect {
            x: 10.0,
            y: 10.0,
            w: 300.0,
            h: 44.0,
        };
        assert_eq!(compact_within(WORK, c, 44.0), c);
    }

    #[test]
    fn default_is_top_center_with_margin() {
        let r = place(WORK, (300.0, 44.0), 44.0, 1.0, None);
        assert_eq!(
            r,
            Rect {
                x: 810.0,
                y: 8.0,
                w: 300.0,
                h: 44.0
            }
        );
        // Expandida crece hacia abajo desde el mismo borde superior.
        let e = place(WORK, (360.0, 300.0), 44.0, 1.0, None);
        assert_eq!((e.x, e.y), (780.0, 8.0));
    }

    #[test]
    fn default_respects_scale_and_monitor_offset() {
        let work = Rect {
            x: 1920.0,
            y: 0.0,
            w: 2560.0,
            h: 1400.0,
        };
        let r = place(work, (450.0, 66.0), 66.0, 1.5, None);
        assert!((r.y - 12.0).abs() < 1e-9);
        assert_eq!(r.x, 1920.0 + (2560.0 - 450.0) / 2.0);
    }

    #[test]
    fn bottom_half_grows_upwards() {
        let compact = place(WORK, (300.0, 44.0), 44.0, 1.0, Some((0.5, 0.9)));
        let expanded = place(WORK, (360.0, 300.0), 44.0, 1.0, Some((0.5, 0.9)));
        assert_eq!(compact.y + compact.h, expanded.y + expanded.h);
    }

    #[test]
    fn placement_never_leaves_the_work_area() {
        let r = place(WORK, (360.0, 300.0), 44.0, 1.0, Some((1.0, 0.0)));
        assert_eq!((r.x, r.y), (1560.0, 0.0));
        let r = place(WORK, (360.0, 300.0), 44.0, 1.0, Some((0.0, 1.0)));
        assert_eq!((r.x, r.y), (0.0, 740.0));
    }

    #[test]
    fn snaps_to_edges_and_center() {
        let near_left_top = Rect {
            x: 10.0,
            y: 15.0,
            w: 300.0,
            h: 44.0,
        };
        assert_eq!(
            snap(WORK, near_left_top, 1.0),
            Rect {
                x: 8.0,
                y: 8.0,
                w: 300.0,
                h: 44.0
            }
        );
        let near_center = Rect {
            x: 800.0,
            y: 500.0,
            w: 300.0,
            h: 44.0,
        };
        assert_eq!(snap(WORK, near_center, 1.0).x, 810.0);
        let near_right_bottom = Rect {
            x: 1600.0,
            y: 990.0,
            w: 300.0,
            h: 44.0,
        };
        assert_eq!(
            snap(WORK, near_right_bottom, 1.0),
            Rect {
                x: 1612.0,
                y: 988.0,
                w: 300.0,
                h: 44.0
            }
        );
        let free = Rect {
            x: 400.0,
            y: 400.0,
            w: 300.0,
            h: 44.0,
        };
        assert_eq!(snap(WORK, free, 1.0), free);
    }

    #[test]
    fn fractions_round_trip() {
        let r = Rect {
            x: 400.0,
            y: 400.0,
            w: 300.0,
            h: 44.0,
        };
        let (fx, fy) = to_fractions(WORK, r);
        let back = place(
            WORK,
            (300.0, 44.0),
            44.0,
            1.0,
            Some((fx as f64 / FRACTION, fy as f64 / FRACTION)),
        );
        assert!((back.x - r.x).abs() < 1.0 && (back.y - r.y).abs() < 1.0);
    }
}
