//! Tema adaptativo al fondo: con cualquier fondo, el texto, las cifras y los colores de
//! estado siempre se leen. Logica pura (sin web), con pruebas nativas.
//!
//! Idea: el vidrio (una capa translucida) se compone sobre cada muestra del fondo. Se sube la
//! opacidad del vidrio hasta que la tinta cumple su contraste contra el PEOR compuesto, y los
//! demas colores se corrigen con `ajustar_para_contraste` (que conserva el tono).

/// Color sRGB de 8 bits por canal.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

/// Claro = fondo claro con tinta oscura. Oscuro = fondo oscuro con tinta crema.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Modo {
    Claro,
    Oscuro,
}

/// Todos los colores y opacidades que la interfaz necesita para leerse sobre un fondo.
#[derive(Clone, Debug, PartialEq)]
pub struct Tema {
    pub modo: Modo,
    pub tinta: Rgb,
    pub tinta_2: Rgb,
    pub tinta_3: Rgb,
    pub vidrio: Rgb,
    pub vidrio_alfa: f32,
    pub vidrio_alfa_fuerte: f32,
    pub acento: Rgb,
    pub acento_tinta: Rgb,
    pub cifra: Rgb,
    pub bien: Rgb,
    pub atencion: Rgb,
    pub riesgo: Rgb,
    pub series: [Rgb; 4],
    pub sombra_alfa: f32,
}

/// Un fondo elegible: su CSS y unas muestras de color para calcular el tema sin canvas.
#[derive(Clone, Debug, PartialEq)]
pub struct Fondo {
    pub id: String,
    pub nombre: String,
    /// Valor para la propiedad CSS `background`.
    pub css: String,
    /// Colores representativos del fondo.
    pub muestras: Vec<Rgb>,
}

impl Rgb {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }
    pub fn hex(&self) -> String {
        String::new()
    }
    pub fn tripleta(&self) -> String {
        String::new()
    }
    pub fn desde_hex(_s: &str) -> Option<Rgb> {
        None
    }
}

pub fn luminancia(_c: Rgb) -> f64 {
    0.0
}
pub fn contraste(_a: Rgb, _b: Rgb) -> f64 {
    0.0
}
pub fn mezclar(arriba: Rgb, _abajo: Rgb, _alfa: f32) -> Rgb {
    arriba
}
pub fn ajustar_para_contraste(color: Rgb, _contra: Rgb, _minimo: f64) -> Rgb {
    color
}
fn tema_con_tope(_muestras: &[Rgb], _tope: f32) -> Tema {
    let c = Rgb::new(0, 0, 0);
    Tema {
        modo: Modo::Oscuro,
        tinta: c,
        tinta_2: c,
        tinta_3: c,
        vidrio: c,
        vidrio_alfa: 0.0,
        vidrio_alfa_fuerte: 0.0,
        acento: c,
        acento_tinta: c,
        cifra: c,
        bien: c,
        atencion: c,
        riesgo: c,
        series: [c; 4],
        sombra_alfa: 0.0,
    }
}
pub fn tema_para(muestras: &[Rgb]) -> Tema {
    tema_con_tope(muestras, 0.94)
}
pub fn variables_css(_t: &Tema) -> Vec<(String, String)> {
    Vec::new()
}
pub fn fondos_predefinidos() -> Vec<Fondo> {
    Vec::new()
}

fn a_hsl(_c: Rgb) -> (f64, f64, f64) {
    (0.0, 0.0, 0.0)
}
fn desde_hsl(_h: f64, _s: f64, _l: f64) -> Rgb {
    Rgb::new(0, 0, 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const NEGRO: Rgb = Rgb::new(0, 0, 0);
    const BLANCO: Rgb = Rgb::new(255, 255, 255);
    const EPS: f64 = 1e-9;

    fn hex(s: &str) -> Rgb {
        Rgb::desde_hex(s).unwrap_or(NEGRO)
    }

    fn tono(c: Rgb) -> f64 {
        a_hsl(c).0
    }

    /// Diferencia circular de tono en grados.
    fn dif_tono(a: Rgb, b: Rgb) -> f64 {
        let d = (tono(a) - tono(b)).abs();
        d.min(360.0 - d)
    }

    // ---------- Rgb ----------

    #[test]
    fn rgb_hex_tripleta_y_desde_hex() {
        let c = Rgb::new(195, 219, 166);
        assert_eq!(c.hex(), "#c3dba6");
        assert_eq!(c.tripleta(), "195 219 166");
        assert_eq!(Rgb::desde_hex("#c3dba6"), Some(c));
        assert_eq!(Rgb::desde_hex("C3DBA6"), Some(c));
        assert_eq!(Rgb::desde_hex("#fff"), Some(BLANCO));
        assert_eq!(Rgb::new(0, 5, 255).hex(), "#0005ff");
    }

    #[test]
    fn desde_hex_rechaza_basura() {
        for malo in ["", "#", "#12345", "#1234567", "#gg0000", "+f+f+f", "#ñ0000", "azul"] {
            assert_eq!(Rgb::desde_hex(malo), None, "debia rechazar {malo:?}");
        }
    }

    // ---------- luminancia y contraste ----------

    #[test]
    fn luminancia_de_extremos() {
        assert!((luminancia(NEGRO) - 0.0).abs() < EPS);
        assert!((luminancia(BLANCO) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn contraste_negro_blanco_es_21() {
        assert!((contraste(NEGRO, BLANCO) - 21.0).abs() < 1e-6);
        assert!((contraste(BLANCO, NEGRO) - 21.0).abs() < 1e-6);
    }

    #[test]
    fn contraste_mismo_color_es_1() {
        for c in [NEGRO, BLANCO, hex("#777777"), hex("#c0392b")] {
            assert!((contraste(c, c) - 1.0).abs() < EPS);
        }
    }

    #[test]
    fn contraste_777777_contra_blanco_es_aprox_4_48() {
        let v = contraste(hex("#777777"), BLANCO);
        assert!((v - 4.48).abs() < 0.01, "contraste {v}");
    }

    // ---------- mezclar ----------

    #[test]
    fn mezclar_en_los_extremos() {
        let a = hex("#c3dba6");
        let b = hex("#12130f");
        assert_eq!(mezclar(a, b, 0.0), b);
        assert_eq!(mezclar(a, b, 1.0), a);
        assert_eq!(mezclar(a, b, -3.0), b);
        assert_eq!(mezclar(a, b, 7.0), a);
        assert_eq!(mezclar(a, b, f32::NAN), b);
    }

    #[test]
    fn mezclar_a_la_mitad_promedia() {
        assert_eq!(mezclar(BLANCO, NEGRO, 0.5), Rgb::new(128, 128, 128));
    }

    // ---------- ajustar_para_contraste ----------

    #[test]
    fn ajustar_no_toca_lo_que_ya_cumple() {
        let c = hex("#f4f0e8");
        assert_eq!(ajustar_para_contraste(c, hex("#12130f"), 7.0), c);
    }

    #[test]
    fn ajustar_caso_facil_conserva_tono_y_llega() {
        // Verde sobre blanco: hay que oscurecerlo.
        let verde = hex("#7fbf6a");
        let r = ajustar_para_contraste(verde, BLANCO, 4.5);
        assert!(contraste(r, BLANCO) >= 4.5, "contraste {}", contraste(r, BLANCO));
        assert!(dif_tono(verde, r) <= 4.0, "tono {} vs {}", tono(verde), tono(r));
        assert!(luminancia(r) < luminancia(verde));
        // Verde oscuro sobre fondo oscuro: hay que aclararlo.
        let fondo = hex("#12130f");
        let oscuro = hex("#2f5d24");
        let r2 = ajustar_para_contraste(oscuro, fondo, 4.5);
        assert!(contraste(r2, fondo) >= 4.5);
        assert!(dif_tono(oscuro, r2) <= 4.0);
        assert!(luminancia(r2) > luminancia(oscuro));
    }

    #[test]
    fn ajustar_caso_dificil_gris_medio() {
        let gris = hex("#808080");
        let r = ajustar_para_contraste(gris, gris, 4.5);
        assert!(contraste(r, gris) >= 4.5, "contraste {}", contraste(r, gris));
        // Un color con tono contra gris medio, minimo 3.
        let rojo = hex("#e5735f");
        let r2 = ajustar_para_contraste(rojo, gris, 3.0);
        assert!(contraste(r2, gris) >= 3.0);
        assert!(dif_tono(rojo, r2) <= 4.0, "tono {} vs {}", tono(rojo), tono(r2));
    }

    #[test]
    fn ajustar_inalcanzable_devuelve_negro_o_blanco() {
        // Contra gris medio el mejor contraste posible es ~5.3 (negro): 7 no se alcanza.
        let gris = hex("#808080");
        let r = ajustar_para_contraste(gris, gris, 7.0);
        assert_eq!(r, NEGRO);
        let r2 = ajustar_para_contraste(hex("#5eead4"), hex("#6a6a6a"), 12.0);
        assert!(r2 == NEGRO || r2 == BLANCO);
    }

    #[test]
    fn ajustar_no_muta_ni_depende_de_estado() {
        let c = hex("#e0b84f");
        let a = ajustar_para_contraste(c, BLANCO, 3.0);
        let b = ajustar_para_contraste(c, BLANCO, 3.0);
        assert_eq!(a, b);
        assert_eq!(c, hex("#e0b84f"));
    }

    // ---------- hsl interno ----------

    #[test]
    fn hsl_ida_y_vuelta() {
        for c in [hex("#c3dba6"), hex("#3f5a2c"), hex("#e5735f"), hex("#808080"), NEGRO, BLANCO] {
            let (h, s, l) = a_hsl(c);
            let v = desde_hsl(h, s, l);
            let dr = i32::from(v.r) - i32::from(c.r);
            let dg = i32::from(v.g) - i32::from(c.g);
            let db = i32::from(v.b) - i32::from(c.b);
            assert!(dr.abs() <= 1 && dg.abs() <= 1 && db.abs() <= 1, "{c:?} -> {v:?}");
        }
    }

    // ---------- reglas de tema_para ----------

    /// Lista de reglas incumplidas contra el peor compuesto de CADA muestra.
    fn violaciones(t: &Tema, muestras: &[Rgb]) -> Vec<String> {
        let mut v = Vec::new();
        let mut req = |nombre: &str, fg: Rgb, comp: Rgb, min: f64| {
            let c = contraste(fg, comp);
            if c < min {
                v.push(format!("{nombre} {} sobre {} = {c:.3} < {min}", fg.hex(), comp.hex()));
            }
        };
        for m in muestras {
            let comp = mezclar(t.vidrio, *m, t.vidrio_alfa);
            req("tinta", t.tinta, comp, 7.0);
            req("tinta_2", t.tinta_2, comp, 4.5);
            req("tinta_3", t.tinta_3, comp, 4.5);
            req("acento", t.acento, comp, 3.0);
            req("cifra", t.cifra, comp, 4.5);
            req("bien", t.bien, comp, 3.0);
            req("atencion", t.atencion, comp, 3.0);
            req("riesgo", t.riesgo, comp, 3.0);
            for (i, s) in t.series.iter().enumerate() {
                req(&format!("serie_{}", i + 1), *s, comp, 3.0);
            }
        }
        req("acento_tinta", t.acento_tinta, t.acento, 4.5);
        v
    }

    fn fondos_sinteticos() -> Vec<(&'static str, Vec<Rgb>)> {
        let ruido: Vec<Rgb> = (0..30)
            .map(|i| if i % 2 == 0 { hex("#f5f5f5") } else { hex("#101010") })
            .collect();
        vec![
            ("negro", vec![NEGRO]),
            ("blanco", vec![BLANCO]),
            ("gris 50", vec![hex("#808080")]),
            ("amarillo", vec![hex("#ffd400")]),
            ("azul", vec![hex("#0a1a5c")]),
            ("rojo", vec![hex("#c0392b")]),
            ("foto ruidosa", ruido),
        ]
    }

    #[test]
    fn reglas_con_fondos_sinteticos() {
        for (nombre, muestras) in fondos_sinteticos() {
            let t = tema_para(&muestras);
            let v = violaciones(&t, &muestras);
            assert!(v.is_empty(), "{nombre}: {v:#?}");
            assert!(t.vidrio_alfa <= 0.94 + 1e-6, "{nombre}: alfa {}", t.vidrio_alfa);
        }
    }

    #[test]
    fn reglas_con_todos_los_fondos_predefinidos() {
        for f in fondos_predefinidos() {
            let t = tema_para(&f.muestras);
            let v = violaciones(&t, &f.muestras);
            assert!(v.is_empty(), "{}: {v:#?}", f.id);
        }
    }

    #[test]
    fn regla_1_modo_y_colores_base() {
        let claro = tema_para(&[BLANCO]);
        assert_eq!(claro.modo, Modo::Claro);
        assert_eq!(claro.vidrio, hex("#fbf9f6"));
        assert!((claro.sombra_alfa - 0.18).abs() < 1e-6);
        assert!(luminancia(claro.tinta) < 0.05, "tinta oscura");
        let oscuro = tema_para(&[NEGRO]);
        assert_eq!(oscuro.modo, Modo::Oscuro);
        assert_eq!(oscuro.vidrio, hex("#12130f"));
        assert!((oscuro.sombra_alfa - 0.45).abs() < 1e-6);
        assert!(luminancia(oscuro.tinta) > 0.6, "tinta crema");
        // Umbral 0.40: gris 50 % (lum 0.21) es oscuro, #c8c8c8 (lum 0.58) es claro.
        assert_eq!(tema_para(&[hex("#808080")]).modo, Modo::Oscuro);
        assert_eq!(tema_para(&[hex("#c8c8c8")]).modo, Modo::Claro);
        // Foto ruidosa: promedio gris medio, modo oscuro.
        let ruido = fondos_sinteticos().pop().map(|(_, m)| m).unwrap_or_default();
        assert_eq!(tema_para(&ruido).modo, Modo::Oscuro);
    }

    #[test]
    fn regla_2_alfa_inicial_paso_y_fuerte() {
        // Negro: el vidrio oscuro ya cumple con el alfa inicial de 0.30.
        let t = tema_para(&[NEGRO]);
        assert!((t.vidrio_alfa - 0.30).abs() < 1e-6, "alfa {}", t.vidrio_alfa);
        assert!((t.vidrio_alfa_fuerte - 0.52).abs() < 1e-6);
        // Blanco: el vidrio claro ya cumple con 0.40.
        let b = tema_para(&[BLANCO]);
        assert!((b.vidrio_alfa - 0.40).abs() < 1e-6, "alfa {}", b.vidrio_alfa);
        // Caso exigente: el alfa subio en pasos de 0.02 y respeta el tope.
        for (_, m) in fondos_sinteticos() {
            let t = tema_para(&m);
            let pasos = (t.vidrio_alfa * 100.0).round() as i32;
            assert_eq!(pasos % 2, 0, "alfa {} no cae en pasos de 0.02", t.vidrio_alfa);
            let esperado = (t.vidrio_alfa + 0.22).min(0.97);
            assert!((t.vidrio_alfa_fuerte - esperado).abs() < 1e-6);
            assert!(t.vidrio_alfa_fuerte <= 0.97 + 1e-6);
        }
    }

    #[test]
    fn regla_2_alfa_es_el_minimo_que_cumple() {
        // Si se baja un paso, la tinta deja de cumplir 7 (o ya estaba en el alfa inicial).
        for (nombre, muestras) in fondos_sinteticos() {
            let t = tema_para(&muestras);
            let inicial = if t.modo == Modo::Oscuro { 0.30 } else { 0.40 };
            if t.vidrio_alfa <= inicial + 1e-6 {
                continue;
            }
            let menor = t.vidrio_alfa - 0.02;
            let peor = muestras
                .iter()
                .map(|m| contraste(t.tinta, mezclar(t.vidrio, *m, menor)))
                .fold(f64::MAX, f64::min);
            let peor2 = muestras
                .iter()
                .map(|m| contraste(t.tinta_3, mezclar(t.vidrio, *m, menor)))
                .fold(f64::MAX, f64::min);
            assert!(peor < 7.0 || peor2 < 4.5, "{nombre}: el alfa {menor} ya cumplia");
        }
    }

    #[test]
    fn regla_3_tintas_secundarias_son_mas_suaves_pero_legibles() {
        for (nombre, muestras) in fondos_sinteticos() {
            let t = tema_para(&muestras);
            // Mas cerca del vidrio que la tinta (menos contraste contra el vidrio solido).
            let c1 = contraste(t.tinta, t.vidrio);
            let c2 = contraste(t.tinta_2, t.vidrio);
            let c3 = contraste(t.tinta_3, t.vidrio);
            assert!(c2 <= c1 + 1e-9 && c3 <= c2 + 1e-9, "{nombre}: {c1} {c2} {c3}");
        }
    }

    #[test]
    fn regla_4_acento_y_su_tinta() {
        let oscuro = tema_para(&[NEGRO]);
        let claro = tema_para(&[BLANCO]);
        // Con fondos faciles el musgo base apenas cambia de tono.
        assert!(dif_tono(oscuro.acento, hex("#c3dba6")) <= 4.0);
        assert!(dif_tono(claro.acento, hex("#3f5a2c")) <= 4.0);
        for (_, m) in fondos_sinteticos() {
            let t = tema_para(&m);
            assert!(contraste(t.acento_tinta, t.acento) >= 4.5);
        }
        // acento_tinta es el de mayor contraste entre clara y oscura (o su ajuste).
        assert!(luminancia(oscuro.acento_tinta) < luminancia(oscuro.acento));
        assert!(luminancia(claro.acento_tinta) > luminancia(claro.acento));
    }

    #[test]
    fn regla_5_cifra_elige_acento_solo_si_se_lee() {
        for (nombre, muestras) in fondos_sinteticos() {
            let t = tema_para(&muestras);
            assert!(t.cifra == t.tinta || t.cifra == t.acento, "{nombre}");
            let peor = muestras
                .iter()
                .map(|m| contraste(t.acento, mezclar(t.vidrio, *m, t.vidrio_alfa)))
                .fold(f64::MAX, f64::min);
            if peor >= 4.5 {
                assert_eq!(t.cifra, t.acento, "{nombre}");
            } else {
                assert_eq!(t.cifra, t.tinta, "{nombre}");
            }
        }
    }

    #[test]
    fn regla_6_colores_de_estado_conservan_el_tono() {
        let t = tema_para(&[NEGRO]);
        assert!(dif_tono(t.bien, hex("#7fbf6a")) <= 4.0);
        assert!(dif_tono(t.atencion, hex("#e0b84f")) <= 4.0);
        assert!(dif_tono(t.riesgo, hex("#e5735f")) <= 4.0);
        // Sobre claro cambian de luminosidad pero siguen siendo reconocibles.
        let c = tema_para(&[BLANCO]);
        assert!(dif_tono(c.bien, hex("#7fbf6a")) <= 6.0);
        assert!(dif_tono(c.riesgo, hex("#e5735f")) <= 6.0);
        assert!(luminancia(c.riesgo) < luminancia(hex("#e5735f")));
    }

    #[test]
    fn tope_de_alfa_bajo_se_cubre_con_ajuste_a_blanco_o_negro() {
        // Con un tope de alfa insuficiente las reglas se cumplen igual por ajuste de color.
        for tope in [0.30_f32, 0.45, 0.60] {
            for (nombre, muestras) in fondos_sinteticos() {
                let t = tema_con_tope(&muestras, tope);
                assert!(t.vidrio_alfa <= tope + 1e-6, "{nombre}: alfa {}", t.vidrio_alfa);
                let v = violaciones(&t, &muestras);
                assert!(v.is_empty(), "{nombre} tope {tope}: {v:#?}");
            }
        }
        // Y el alfa si llega al tope cuando hace falta (gris medio con tope 0.45).
        let t = tema_con_tope(&[hex("#808080")], 0.45);
        assert!((t.vidrio_alfa - 0.45).abs() < 0.011, "alfa {}", t.vidrio_alfa);
    }

    #[test]
    fn barrido_pseudoaleatorio_de_fondos() {
        // Generador congruencial: determinista, sin dependencias.
        let mut estado: u64 = 0x2545_F491_4F6C_DD1D;
        let mut siguiente = move || {
            estado = estado
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (estado >> 33) as u32
        };
        for caso in 0..400 {
            let n = 1 + (siguiente() % 9) as usize;
            let muestras: Vec<Rgb> = (0..n)
                .map(|_| {
                    let v = siguiente();
                    Rgb::new((v & 255) as u8, ((v >> 8) & 255) as u8, ((v >> 16) & 255) as u8)
                })
                .collect();
            let t = tema_para(&muestras);
            let v = violaciones(&t, &muestras);
            assert!(v.is_empty(), "caso {caso} {muestras:?}: {v:#?}");
        }
    }

    #[test]
    fn muestras_vacias_dan_el_tema_bosque() {
        let por_defecto = tema_para(&[]);
        let bosque = fondos_predefinidos().remove(0);
        assert_eq!(por_defecto, tema_para(&bosque.muestras));
        assert_eq!(por_defecto.modo, Modo::Oscuro);
    }

    #[test]
    fn tema_para_no_muta_sus_entradas() {
        let muestras = vec![hex("#ffd400"), hex("#0a1a5c")];
        let copia = muestras.clone();
        let _ = tema_para(&muestras);
        assert_eq!(muestras, copia);
    }

    // ---------- variables_css ----------

    #[test]
    fn variables_css_nombres_y_formato() {
        let t = tema_para(&[hex("#33452a")]);
        let vars = variables_css(&t);
        let nombres: Vec<&str> = vars.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(
            nombres,
            [
                "--tinta",
                "--tinta-2",
                "--tinta-3",
                "--tinta-rgb",
                "--vidrio-rgb",
                "--vidrio-alfa",
                "--vidrio-alfa-fuerte",
                "--acento",
                "--acento-rgb",
                "--acento-tinta",
                "--cifra",
                "--bien",
                "--atencion",
                "--riesgo",
                "--serie-1",
                "--serie-2",
                "--serie-3",
                "--serie-4",
                "--sombra-alfa",
                "color-scheme",
            ]
        );
        let valor = |n: &str| vars.iter().find(|(k, _)| k == n).map(|(_, v)| v.clone());
        let es_hex = |s: &str| s.len() == 7 && s.starts_with('#') && Rgb::desde_hex(s).is_some();
        for n in [
            "--tinta", "--tinta-2", "--tinta-3", "--acento", "--acento-tinta", "--cifra", "--bien",
            "--atencion", "--riesgo", "--serie-1", "--serie-2", "--serie-3", "--serie-4",
        ] {
            let v = valor(n).unwrap_or_default();
            assert!(es_hex(&v), "{n} = {v:?}");
        }
        assert_eq!(valor("--tinta"), Some(t.tinta.hex()));
        assert_eq!(valor("--tinta-rgb"), Some(t.tinta.tripleta()));
        assert_eq!(valor("--vidrio-rgb"), Some(t.vidrio.tripleta()));
        assert_eq!(valor("--acento-rgb"), Some(t.acento.tripleta()));
        assert_eq!(valor("--serie-3"), Some(t.series[2].hex()));
        assert_eq!(valor("--vidrio-alfa"), Some(format!("{:.2}", t.vidrio_alfa)));
        assert_eq!(valor("--vidrio-alfa-fuerte"), Some(format!("{:.2}", t.vidrio_alfa_fuerte)));
        assert_eq!(valor("--sombra-alfa"), Some("0.45".to_string()));
        assert_eq!(valor("color-scheme"), Some("dark".to_string()));
        let claro = variables_css(&tema_para(&[BLANCO]));
        let cs = claro.iter().find(|(k, _)| k == "color-scheme").map(|(_, v)| v.as_str());
        assert_eq!(cs, Some("light"));
        let sombra = claro.iter().find(|(k, _)| k == "--sombra-alfa").map(|(_, v)| v.as_str());
        assert_eq!(sombra, Some("0.18"));
    }

    // ---------- fondos_predefinidos ----------

    #[test]
    fn fondos_predefinidos_son_ocho_y_validos() {
        let fondos = fondos_predefinidos();
        assert_eq!(fondos.len(), 8);
        assert_eq!(fondos[0].id, "bosque");
        let ids: std::collections::HashSet<&str> = fondos.iter().map(|f| f.id.as_str()).collect();
        assert_eq!(ids.len(), 8, "ids repetidos");
        for esperado in ["bosque", "niebla", "atardecer", "oceano", "aurora", "arena", "grafito", "cielo"] {
            assert!(ids.contains(esperado), "falta {esperado}");
        }
        for f in &fondos {
            assert!(!f.nombre.is_empty(), "{}", f.id);
            assert!(!f.css.is_empty(), "{}", f.id);
            assert!(!f.muestras.is_empty(), "{}", f.id);
            assert!(!f.css.contains('\u{2014}'), "sin rayas largas");
            assert!(!f.nombre.contains('\u{2014}'));
        }
    }

    #[test]
    fn fondos_predefinidos_cubren_modos_claro_y_oscuro() {
        let modo = |id: &str| {
            fondos_predefinidos()
                .into_iter()
                .find(|f| f.id == id)
                .map(|f| tema_para(&f.muestras).modo)
        };
        assert_eq!(modo("bosque"), Some(Modo::Oscuro));
        assert_eq!(modo("oceano"), Some(Modo::Oscuro));
        assert_eq!(modo("aurora"), Some(Modo::Oscuro));
        assert_eq!(modo("niebla"), Some(Modo::Claro));
        assert_eq!(modo("arena"), Some(Modo::Claro));
        assert_eq!(modo("cielo"), Some(Modo::Claro));
    }
}
