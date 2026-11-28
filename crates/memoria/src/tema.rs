//! Tema adaptativo al fondo: con cualquier fondo, el texto, las cifras y los colores de
//! estado siempre se leen. Logica pura (sin web), con pruebas nativas.
//!
//! Idea, en dos capas:
//! 1. Velo de lectura: el texto que va DIRECTO sobre el fondo (etiquetas, titulos, bajada, notas)
//!    no tiene vidrio debajo. Un velo casi negro (modo Oscuro) o casi blanco (modo Claro) sube su
//!    opacidad, de 0 a 0.72 en pasos de 0.02, hasta que sobre CADA muestra velada la tinta pasa 7:1,
//!    la tinta_2 5.0:1 y la tinta_3 y el acento 5.0:1. Todo lo demas corre sobre muestras veladas.
//!    Bien, atencion y riesgo (cifras y estados) tambien se leen como texto: 4.5:1 contra la peor
//!    superficie.
//! 2. Vidrio: se compone sobre cada muestra velada. La peor superficie donde se pinta texto no es
//!    el vidrio liso: es el vidrio normal o fuerte con la capa de relleno encima (chips, nodos,
//!    filas: tinta al 0.10) y, en modo oscuro, con el reflejo blanco de la tarjeta (0.08). El velo
//!    y la opacidad del vidrio se eligen juntos (la pareja de menor costo) para que la tinta
//!    extrema del modo llegue a MIN_SUPERFICIE contra esa peor superficie, en cada muestra. Los
//!    demas colores se corrigen con `ajustar_rango` (que conserva el tono) para que tinta_2,
//!    tinta_3, acento y cifra den al menos 5.0:1 contra todas esas superficies. Si ni el tope
//!    alcanza, el ajuste lleva los colores hacia blanco o negro.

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
    /// Velo de lectura: color casi negro (modo Oscuro) o casi blanco (modo Claro) que se pone
    /// sobre el fondo, con la opacidad minima para que el texto que va directo sobre el fondo
    /// (sin vidrio) tambien se lea.
    pub velo: Rgb,
    pub velo_alfa: f32,
    /// Acento de relleno (botones primarios, barra de progreso, anillos): conserva el tono
    /// saturado de la paleta de acentos. Solo `acento_tinta` encima debe leerse (4.5:1).
    pub acento: Rgb,
    pub acento_tinta: Rgb,
    /// El mismo tono del acento, corregido para usarlo como texto (etiquetas, enlaces): 5.0:1
    /// contra la peor superficie. Sube la luminosidad lo justo, sin ir a blanco si se puede.
    pub acento_texto: Rgb,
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
    /// Malla de manchas de los fondos predefinidos: sus variables CSS se animan, asi que al
    /// cambiar de fondo uno se transforma en el otro. None en una imagen subida.
    pub malla: Option<Malla>,
}

/// Fondo de tres manchas de color sobre un degradado de dos paradas. Todos los predefinidos
/// comparten esta forma para que el cambio entre ellos sea una transformacion continua.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Malla {
    /// Color y posicion (x %, y %) de cada mancha.
    pub manchas: [(Rgb, u8, u8); 3],
    /// Degradado de base, de arriba a la izquierda hacia abajo a la derecha.
    pub base: (Rgb, Rgb),
}

// ---------------------------------------------------------------------------------------------
// Constantes de diseno
// ---------------------------------------------------------------------------------------------

/// Tinta y vidrio por modo (el contrato del coordinador).
const TINTA_OSCURA: Rgb = Rgb::new(0x16, 0x15, 0x0f);
const TINTA_CLARA: Rgb = Rgb::new(0xf4, 0xf0, 0xe8);
const VIDRIO_CLARO: Rgb = Rgb::new(0xfb, 0xf9, 0xf6);
const VIDRIO_OSCURO: Rgb = Rgb::new(0x12, 0x13, 0x0f);
/// Acentos que resaltan, como (sobre vidrio oscuro, sobre vidrio claro). Ninguno es verde ni negro.
/// El primero, coral, es la firma: se usa cuando el fondo casi no tiene color.
const ACENTOS: [(Rgb, Rgb); 5] = [
    (Rgb::new(0xff, 0x6b, 0x4a), Rgb::new(0xd6, 0x39, 0x1a)), // coral
    (Rgb::new(0xff, 0x5c, 0xa8), Rgb::new(0xd1, 0x1f, 0x78)), // magenta
    (Rgb::new(0xa7, 0x8b, 0xff), Rgb::new(0x6a, 0x45, 0xf5)), // violeta
    (Rgb::new(0x4c, 0xd4, 0xff), Rgb::new(0x00, 0x6f, 0xbd)), // cian
    (Rgb::new(0xff, 0xb8, 0x4d), Rgb::new(0xc2, 0x68, 0x00)), // ambar (solo sobre vidrio oscuro)
];
/// Indice del ambar: sobre vidrio claro se vuelve marron, por eso ahi no se usa.
const ACENTO_AMBAR: usize = 4;
/// Por debajo de esta croma media el fondo cuenta como sin color.
const CROMA_MIN_FONDO: f64 = 0.06;
/// Colores de estado y de series (se corrigen por contraste, el tono se conserva).
const BIEN: Rgb = Rgb::new(0x7f, 0xbf, 0x6a);
const ATENCION: Rgb = Rgb::new(0xe0, 0xb8, 0x4f);
const RIESGO: Rgb = Rgb::new(0xe5, 0x73, 0x5f);
const SERIES: [Rgb; 4] = [
    Rgb::new(0xe6, 0xd1, 0x8a), // oro
    Rgb::new(0xc3, 0xdb, 0xa6), // musgo
    Rgb::new(0x5e, 0xea, 0xd4), // turquesa
    Rgb::new(0xd8, 0xb4, 0xfe), // lila
];

/// Luminancia (WCAG) por encima de la cual el fondo cuenta como claro.
const UMBRAL_FONDO_CLARO: f64 = 0.40;
/// Contrastes minimos (WCAG): tinta AAA, texto AA, grafico y componentes 3:1.
const MIN_TINTA: f64 = 7.0;
const MIN_TEXTO: f64 = 4.5;
/// Texto del boton primario (`acento_tinta` sobre `acento`), con y sin su brillo blanco inset.
const MIN_BOTON: f64 = 5.0;
/// Parte de blanco que el brillo inset del boton suma al relleno.
pub const BRILLO_BOTON: f32 = 0.18;
/// Texto pequeno (11 a 13 px, etiquetas y notas): margen sobre 4.5 porque la mancha local puede
/// quedar por debajo del promedio de las muestras.
const MIN_TEXTO_PEQUENO: f64 = 5.0;
/// tinta_2 pide un poco mas que tinta_3 (que va en 5.0) para que la escalera tinta, tinta_2,
/// tinta_3 conserve un escalon visible aunque la peor superficie deje poco margen.
const MIN_TINTA_2: f64 = 5.6;
const MIN_GRAFICO: f64 = 3.0;
/// Velo de lectura: casi negro sobre fondos oscuros, casi blanco sobre claros. Sube de 0 en pasos
/// de 0.02 (en centesimas) hasta el tope.
const VELO_OSCURO: Rgb = Rgb::new(0x0b, 0x0b, 0x0a);
const VELO_CLARO: Rgb = Rgb::new(0xfb, 0xfa, 0xf6);
const VELO_PASO: u32 = 2;
const VELO_TOPE: f32 = 0.72;
/// Opacidad del vidrio: inicio por modo, paso y topes (en centesimas para evitar deriva).
const ALFA_INICIAL_OSCURO: u32 = 30;
const ALFA_INICIAL_CLARO: u32 = 40;
const ALFA_PASO: u32 = 2;
const ALFA_TOPE: f32 = 0.94;
const ALFA_FUERTE_EXTRA: f32 = 0.22;
const ALFA_FUERTE_TOPE: f32 = 0.97;
/// Cuanto de la tinta queda al acercarla al vidrio para tinta_2 y tinta_3.
const PESO_TINTA_2: f32 = 0.85;
const PESO_TINTA_3: f32 = 0.65;
const SOMBRA_OSCURO: f32 = 0.45;
const SOMBRA_CLARO: f32 = 0.18;
/// Capas que la interfaz pinta ENCIMA del vidrio y que cambian la superficie real del texto:
/// el relleno de chips y nodos (tinta al 0.10 en `--relleno-2`)...
const RELLENO_MAX: f32 = 0.10;
/// ...y, en modo oscuro, el reflejo blanco de la tarjeta (el radial principal de
/// `.tarjeta::before` llega a 0.08).
const REFLEJO_MAX: f32 = 0.08;
/// El velo apaga la malla en toda la pagina y el vidrio solo detras de las tarjetas: al elegir la
/// pareja, cada punto de velo cuesta el doble que uno de vidrio.
const PESO_VELO: u32 = 2;
/// Contraste que la tinta extrema del modo (blanco o negro puro) debe alcanzar contra la PEOR
/// superficie. Deja margen para que tinta_2, tinta_3, acento y cifra lleguen a 5.0 sin volverse
/// todos blanco o negro.
const MIN_SUPERFICIE: f64 = 6.5;
/// Pasos de luminosidad HSL al buscar el ajuste (resolucion de 0.1 %).
const PASOS_LUMINOSIDAD: u32 = 1000;

/// Muestras del fondo Bosque: tema por defecto y primer fondo predefinido.
const MUESTRAS_BOSQUE: [Rgb; 6] = [
    Rgb::new(0x5a, 0x4a, 0x1f),
    Rgb::new(0x33, 0x45, 0x2a),
    Rgb::new(0x3a, 0x2f, 0x16),
    Rgb::new(0x15, 0x16, 0x0f),
    Rgb::new(0x0d, 0x0e, 0x0a),
    Rgb::new(0x2c, 0x2d, 0x19),
];

// ---------------------------------------------------------------------------------------------
// Rgb
// ---------------------------------------------------------------------------------------------

impl Rgb {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    /// "#rrggbb" en minusculas.
    pub fn hex(&self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
    }

    /// "r g b", para `rgb(var(--x) / alfa)`.
    pub fn tripleta(&self) -> String {
        format!("{} {} {}", self.r, self.g, self.b)
    }

    /// Acepta "#rrggbb", "rrggbb", "#rgb" y "rgb". Cualquier otra cosa da None.
    pub fn desde_hex(s: &str) -> Option<Rgb> {
        let s = s.trim();
        let s = s.strip_prefix('#').unwrap_or(s);
        if !s.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        let par = |i: usize| u8::from_str_radix(s.get(i..i + 2)?, 16).ok();
        let uno = |i: usize| {
            u8::from_str_radix(s.get(i..i + 1)?, 16)
                .ok()
                .map(|v| v * 17)
        };
        match s.len() {
            6 => Some(Rgb::new(par(0)?, par(2)?, par(4)?)),
            3 => Some(Rgb::new(uno(0)?, uno(1)?, uno(2)?)),
            _ => None,
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Color: luminancia, contraste, mezcla, HSL
// ---------------------------------------------------------------------------------------------

fn canal_lineal(v: u8) -> f64 {
    let c = f64::from(v) / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

/// Luminancia relativa WCAG 2.x (sRGB linealizado), de 0 a 1.
pub fn luminancia(c: Rgb) -> f64 {
    0.2126 * canal_lineal(c.r) + 0.7152 * canal_lineal(c.g) + 0.0722 * canal_lineal(c.b)
}

fn contraste_lum(l1: f64, l2: f64) -> f64 {
    (l1.max(l2) + 0.05) / (l1.min(l2) + 0.05)
}

/// Razon de contraste WCAG entre dos colores, de 1 a 21.
pub fn contraste(a: Rgb, b: Rgb) -> f64 {
    contraste_lum(luminancia(a), luminancia(b))
}

/// Composicion alfa: `arriba` con opacidad `alfa` sobre `abajo`. Alfa fuera de 0..1 se recorta.
pub fn mezclar(arriba: Rgb, abajo: Rgb, alfa: f32) -> Rgb {
    let a = if alfa.is_finite() {
        f64::from(alfa).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let canal = |x: u8, y: u8| (f64::from(x) * a + f64::from(y) * (1.0 - a)).round() as u8;
    Rgb::new(
        canal(arriba.r, abajo.r),
        canal(arriba.g, abajo.g),
        canal(arriba.b, abajo.b),
    )
}

/// Tono (0..360), saturacion y luminosidad (0..1).
fn a_hsl(c: Rgb) -> (f64, f64, f64) {
    let r = f64::from(c.r) / 255.0;
    let g = f64::from(c.g) / 255.0;
    let b = f64::from(c.b) / 255.0;
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let l = (max + min) / 2.0;
    let d = max - min;
    if d < 1e-12 {
        return (0.0, 0.0, l);
    }
    let s = d / (1.0 - (2.0 * l - 1.0).abs()).max(1e-12);
    let h = if max == r {
        ((g - b) / d).rem_euclid(6.0)
    } else if max == g {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    };
    (h * 60.0, s.clamp(0.0, 1.0), l)
}

/// Tono dominante del fondo: promedio circular de los tonos, pesado por su croma. None si el
/// fondo casi no tiene color (grises, cremas muy suaves).
fn tono_dominante(muestras: &[Rgb]) -> Option<f64> {
    if muestras.is_empty() {
        return None;
    }
    let (x, y) = muestras.iter().fold((0.0, 0.0), |(x, y), m| {
        let (h, s, l) = a_hsl(*m);
        let croma = s * (1.0 - (2.0 * l - 1.0).abs());
        let rad = h.to_radians();
        (x + croma * rad.cos(), y + croma * rad.sin())
    });
    let n = muestras.len() as f64;
    if (x * x + y * y).sqrt() / n < CROMA_MIN_FONDO {
        return None;
    }
    Some(y.atan2(x).to_degrees().rem_euclid(360.0))
}

fn distancia_tono(a: f64, b: f64) -> f64 {
    let d = (a - b).abs().rem_euclid(360.0);
    d.min(360.0 - d)
}

/// El acento es el color de la lista mas lejano en tono al fondo, para que siempre resalte.
fn acento_para(muestras: &[Rgb], modo: Modo) -> Rgb {
    let del_modo = |(oscuro, claro): (Rgb, Rgb)| if modo == Modo::Claro { claro } else { oscuro };
    let Some(dominante) = tono_dominante(muestras) else {
        return del_modo(ACENTOS[0]);
    };
    ACENTOS
        .iter()
        .enumerate()
        .filter(|(i, _)| modo == Modo::Oscuro || *i != ACENTO_AMBAR)
        .map(|(_, par)| del_modo(*par))
        .max_by(|a, b| {
            distancia_tono(a_hsl(*a).0, dominante)
                .total_cmp(&distancia_tono(a_hsl(*b).0, dominante))
        })
        .unwrap_or_else(|| del_modo(ACENTOS[0]))
}

fn desde_hsl(h: f64, s: f64, l: f64) -> Rgb {
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let hp = (h / 60.0).rem_euclid(6.0);
    let x = c * (1.0 - (hp % 2.0 - 1.0).abs());
    let (r, g, b) = match hp as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let m = l - c / 2.0;
    let canal = |v: f64| ((v + m) * 255.0).round().clamp(0.0, 255.0) as u8;
    Rgb::new(canal(r), canal(g), canal(b))
}

// ---------------------------------------------------------------------------------------------
// Ajuste de contraste contra un rango de fondos
// ---------------------------------------------------------------------------------------------

/// Rango de luminancias de los fondos compuestos (el mas oscuro y el mas claro).
#[derive(Clone, Copy, Debug)]
struct RangoLum {
    min: f64,
    max: f64,
}

impl RangoLum {
    fn de(color: Rgb) -> Self {
        let l = luminancia(color);
        Self { min: l, max: l }
    }

    fn unir(self, otro: RangoLum) -> Self {
        Self {
            min: self.min.min(otro.min),
            max: self.max.max(otro.max),
        }
    }
}

/// Peor contraste de `color` contra cualquier fondo del rango. Si su luminancia cae dentro del
/// rango, algun fondo se le parece y el contraste peor es 1.
fn peor_contraste(color: Rgb, rango: RangoLum) -> f64 {
    let l = luminancia(color);
    if l >= rango.min && l <= rango.max {
        return 1.0;
    }
    contraste_lum(l, rango.min).min(contraste_lum(l, rango.max))
}

/// Peor contraste de la tinta del boton primario: contra el relleno y contra el relleno con el
/// brillo blanco inset (modelado como `BRILLO_BOTON` de blanco encima).
fn contraste_boton(tinta: Rgb, relleno: Rgb) -> f64 {
    let brillo = mezclar(Rgb::new(255, 255, 255), relleno, BRILLO_BOTON);
    contraste(tinta, relleno).min(contraste(tinta, brillo))
}

/// Relleno mas cercano (misma tinta, mismo tono y saturacion; solo cambia la luminosidad HSL)
/// donde `tinta` llega a `MIN_BOTON`, y cuanto se movio. La tinta clara oscurece el relleno; la
/// oscura lo aclara. `None` si ni llegando al extremo se alcanza.
fn relleno_para_tinta(relleno: Rgb, tinta: Rgb) -> Option<(Rgb, f64)> {
    if contraste_boton(tinta, relleno) >= MIN_BOTON {
        return Some((relleno, 0.0));
    }
    let (h, s, l) = a_hsl(relleno);
    let signo = if luminancia(tinta) > luminancia(relleno) {
        -1.0
    } else {
        1.0
    };
    (1..=PASOS_LUMINOSIDAD)
        .map(|paso| f64::from(paso) / f64::from(PASOS_LUMINOSIDAD))
        .take_while(|d| (0.0..=1.0).contains(&(l + signo * d)))
        .map(|d| (desde_hsl(h, s, l + signo * d), d))
        .find(|(c, _)| contraste_boton(tinta, *c) >= MIN_BOTON)
}

/// Par relleno/tinta del boton primario. Para cada tinta (oscura y clara) busca el relleno que
/// llega a `MIN_BOTON` moviendo lo minimo la luminosidad HSL (mismo tono y saturacion) y se queda
/// con el par que menos cambia el relleno; a igual cambio gana la oscura. Si ninguna llega,
/// relleno intacto y tinta ajustada. Devuelve valores nuevos.
fn par_boton(relleno: Rgb) -> (Rgb, Rgb) {
    [TINTA_OSCURA, TINTA_CLARA]
        .into_iter()
        .filter_map(|t| relleno_para_tinta(relleno, t).map(|(c, d)| (d, c, t)))
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map_or_else(
            || {
                (
                    relleno,
                    ajustar_para_contraste(TINTA_OSCURA, relleno, MIN_BOTON),
                )
            },
            |(_, c, t)| (c, t),
        )
}

/// Mueve la luminosidad HSL (el tono y la saturacion no cambian) hacia claro u oscuro, lo que
/// llegue antes al minimo contra TODO el rango. Si nada llega, el mejor entre blanco y negro.
fn ajustar_rango(color: Rgb, rango: RangoLum, minimo: f64) -> Rgb {
    if peor_contraste(color, rango) >= minimo {
        return color;
    }
    let (h, s, l) = a_hsl(color);
    for paso in 1..=PASOS_LUMINOSIDAD {
        let d = f64::from(paso) / f64::from(PASOS_LUMINOSIDAD);
        let claro = (l + d <= 1.0).then(|| desde_hsl(h, s, l + d));
        let oscuro = (l - d >= 0.0).then(|| desde_hsl(h, s, l - d));
        let mejor = [claro, oscuro]
            .into_iter()
            .flatten()
            .map(|c| (peor_contraste(c, rango), c))
            .filter(|(p, _)| *p >= minimo)
            .max_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((_, c)) = mejor {
            return c;
        }
    }
    let blanco = Rgb::new(255, 255, 255);
    let negro = Rgb::new(0, 0, 0);
    if peor_contraste(blanco, rango) >= peor_contraste(negro, rango) {
        blanco
    } else {
        negro
    }
}

/// Ajusta `color` para que tenga al menos `minimo` de contraste contra `contra`. Conserva el
/// tono (HSL) y mueve la luminosidad hacia claro u oscuro, lo que llegue antes; si nada llega,
/// devuelve blanco o negro (el que mas contraste da).
pub fn ajustar_para_contraste(color: Rgb, contra: Rgb, minimo: f64) -> Rgb {
    ajustar_rango(color, RangoLum::de(contra), minimo)
}

// ---------------------------------------------------------------------------------------------
// Tema
// ---------------------------------------------------------------------------------------------

fn promedio(muestras: &[Rgb]) -> Rgb {
    let n = muestras.len().max(1) as u64;
    let suma = muestras.iter().fold((0_u64, 0_u64, 0_u64), |(r, g, b), c| {
        (r + u64::from(c.r), g + u64::from(c.g), b + u64::from(c.b))
    });
    let medio = |s: u64| ((s + n / 2) / n) as u8;
    Rgb::new(medio(suma.0), medio(suma.1), medio(suma.2))
}

/// Rango de luminancias de las muestras compuestas con el vidrio a esa opacidad.
fn rango_compuestos(muestras: &[Rgb], vidrio: Rgb, alfa: f32) -> RangoLum {
    muestras.iter().fold(
        RangoLum {
            min: f64::MAX,
            max: f64::MIN,
        },
        |r, m| r.unir(RangoLum::de(mezclar(vidrio, *m, alfa))),
    )
}

/// Rango de luminancias de TODAS las superficies donde se pinta texto sobre las muestras ya
/// veladas: el vidrio a la opacidad dada, con la capa de relleno encima (chips, nodos, filas) y,
/// en modo oscuro, con el reflejo de la tarjeta (con y sin relleno). `extrema` es la tinta
/// extrema del modo: el relleno se pinta con la tinta, y la extrema es su caso mas adverso (blanco
/// aclara el vidrio oscuro, negro oscurece el claro).
fn rango_superficies(
    muestras: &[Rgb],
    vidrio: Rgb,
    alfa: f32,
    modo: Modo,
    extrema: Rgb,
) -> RangoLum {
    muestras.iter().fold(
        RangoLum {
            min: f64::MAX,
            max: f64::MIN,
        },
        |r, m| {
            let liso = mezclar(vidrio, *m, alfa);
            let capas = match modo {
                Modo::Oscuro => vec![liso, mezclar(Rgb::new(255, 255, 255), liso, REFLEJO_MAX)],
                Modo::Claro => vec![liso],
            };
            capas.into_iter().fold(r, |r, capa| {
                r.unir(RangoLum::de(capa))
                    .unir(RangoLum::de(mezclar(extrema, capa, RELLENO_MAX)))
            })
        },
    )
}

/// Colores base de cada modo.
struct Base {
    tinta: Rgb,
    vidrio: Rgb,
    velo: Rgb,
    alfa_inicial: u32,
    sombra: f32,
}

fn base_de(modo: Modo) -> Base {
    match modo {
        Modo::Claro => Base {
            tinta: TINTA_OSCURA,
            vidrio: VIDRIO_CLARO,
            velo: VELO_CLARO,
            alfa_inicial: ALFA_INICIAL_CLARO,
            sombra: SOMBRA_CLARO,
        },
        Modo::Oscuro => Base {
            tinta: TINTA_CLARA,
            vidrio: VIDRIO_OSCURO,
            velo: VELO_OSCURO,
            alfa_inicial: ALFA_INICIAL_OSCURO,
            sombra: SOMBRA_OSCURO,
        },
    }
}

/// Velo de lectura minimo: la opacidad (de 0 a `tope`, en pasos de 0.02) con la que el velo sobre
/// CADA muestra hace FACTIBLE la lectura, es decir, la tinta extrema del modo (`extrema`: blanco
/// puro en Oscuro, negro puro en Claro) llega a MIN_TINTA. No se exige que los colores base pasen:
/// el ajuste de color de `tema_con_topes` acerca despues cada tinta y el acento a la extrema,
/// asi que el velo es el menor posible y la malla de color sigue viva. Si ni el tope alcanza
/// devuelve el tope.
fn velo_minimo(muestras: &[Rgb], velo: Rgb, extrema: Rgb, tope: f32) -> f32 {
    let tope_pct = (tope * 100.0).round().max(0.0) as u32;
    let mut pct = 0;
    loop {
        let alfa = pct as f32 / 100.0;
        let cumple = muestras
            .iter()
            .all(|m| contraste(extrema, mezclar(velo, *m, alfa)) >= MIN_TINTA);
        if cumple || pct >= tope_pct {
            return alfa;
        }
        pct = (pct + VELO_PASO).min(tope_pct);
    }
}

/// Pareja (velo, vidrio) en opacidades, de menor costo (PESO_VELO por el velo, mas el vidrio), con la que la tinta extrema llega a
/// MIN_SUPERFICIE contra la peor superficie de todas las muestras. El velo parte del minimo de
/// lectura sobre el fondo desnudo y sube en pasos de VELO_PASO hasta `tope_velo`; el vidrio parte
/// de la opacidad inicial del modo y sube en pasos de ALFA_PASO hasta `tope`. Si ninguna pareja
/// llega, devuelve el maximo de ambos (el ajuste de color cubre el resto).
fn elegir_velo_y_vidrio(
    muestras: &[Rgb],
    base: &Base,
    modo: Modo,
    extrema: Rgb,
    velo_minimo_alfa: f32,
    tope_velo: f32,
    tope: f32,
) -> (f32, f32) {
    let pct = |v: f32| (v * 100.0).round().max(0.0) as u32;
    let (tope_velo_pct, tope_pct) = (pct(tope_velo), pct(tope));
    let alfa_inicial = base.alfa_inicial.min(tope_pct);
    let mut mejor: Option<(u32, u32)> = None;
    let mut velo_pct = pct(velo_minimo_alfa).min(tope_velo_pct);
    loop {
        let cota = mejor.map_or(u32::MAX, |(v, a)| PESO_VELO * v + a);
        if PESO_VELO * velo_pct + alfa_inicial >= cota {
            break;
        }
        let alfa = velo_pct as f32 / 100.0;
        let veladas: Vec<Rgb> = muestras
            .iter()
            .map(|m| mezclar(base.velo, *m, alfa))
            .collect();
        let hallado = (alfa_inicial..=tope_pct)
            .step_by(ALFA_PASO as usize)
            .find(|a| {
                let rango =
                    rango_superficies(&veladas, base.vidrio, *a as f32 / 100.0, modo, extrema);
                peor_contraste(extrema, rango) >= MIN_SUPERFICIE
            });
        if let Some(a) = hallado
            && PESO_VELO * velo_pct + a < cota
        {
            mejor = Some((velo_pct, a));
        }
        if velo_pct >= tope_velo_pct {
            break;
        }
        velo_pct = (velo_pct + VELO_PASO).min(tope_velo_pct);
    }
    let (v, a) = mejor.unwrap_or((tope_velo_pct, tope_pct));
    (v as f32 / 100.0, a as f32 / 100.0)
}

/// Implementacion de `tema_para` con los topes de alfa como parametros (las pruebas los bajan
/// para demostrar que el ajuste de color cubre el caso en que el vidrio o el velo solos no
/// alcanzan).
fn tema_con_topes(muestras: &[Rgb], tope: f32, tope_velo: f32) -> Tema {
    let bosque;
    let muestras = if muestras.is_empty() {
        bosque = MUESTRAS_BOSQUE;
        &bosque[..]
    } else {
        muestras
    };

    // Regla 1: modo segun la luminancia del promedio.
    let modo = if luminancia(promedio(muestras)) > UMBRAL_FONDO_CLARO {
        Modo::Claro
    } else {
        Modo::Oscuro
    };
    let base = base_de(modo);
    let tinta_base = base.tinta;
    let tinta_2_base = mezclar(tinta_base, base.vidrio, PESO_TINTA_2);
    let tinta_3_base = mezclar(tinta_base, base.vidrio, PESO_TINTA_3);
    // El acento sale del tono del fondo original (el velo es casi neutro y le quita croma).
    let acento_base = acento_para(muestras, modo);

    // Regla 0 y 2: velo de lectura y opacidad del vidrio, elegidos juntos. El texto que va directo
    // sobre el fondo (etiquetas, titulos, bajada, notas) no tiene vidrio debajo, asi que el fondo
    // mismo se oscurece (o se aclara) como minimo lo que hace factible su lectura: la tinta
    // extrema del modo (blanco o negro puro) llega a MIN_TINTA sobre cada muestra. Ademas el texto
    // dentro de tarjetas se lee sobre la PEOR superficie (vidrio, relleno y reflejo encima, ver
    // `rango_superficies`): la tinta extrema debe llegar a MIN_SUPERFICIE ahi. Se elige la
    // pareja (velo, vidrio) de menor suma que lo logra, asi un fondo claro dentro de un tema
    // oscuro se resuelve repartiendo entre velo y vidrio en vez de dejar un vidrio casi opaco.
    // Despues el ajuste de color acerca tintas y acento a la extrema (conservando el tono).
    let extrema = match modo {
        Modo::Claro => Rgb::new(0, 0, 0),
        Modo::Oscuro => Rgb::new(255, 255, 255),
    };
    let velo_minimo_alfa = velo_minimo(muestras, base.velo, extrema, tope_velo);
    let (velo_alfa, alfa) = elegir_velo_y_vidrio(
        muestras,
        &base,
        modo,
        extrema,
        velo_minimo_alfa,
        tope_velo,
        tope,
    );
    let veladas: Vec<Rgb> = muestras
        .iter()
        .map(|m| mezclar(base.velo, *m, velo_alfa))
        .collect();
    let muestras = &veladas[..];
    let alfa_fuerte = (alfa + ALFA_FUERTE_EXTRA).min(ALFA_FUERTE_TOPE);

    // Los colores se corrigen contra los compuestos con el vidrio normal y con el fuerte, para
    // que tambien se lean sobre paneles mas opacos.
    let rango = rango_superficies(muestras, base.vidrio, alfa, modo, extrema).unir(
        rango_superficies(muestras, base.vidrio, alfa_fuerte, modo, extrema),
    );
    let corregir = |c: Rgb, minimo: f64| ajustar_rango(c, rango, minimo);
    // El texto de la pagina va sobre el vidrio o directo sobre el fondo velado: se lee en ambos.
    let rango_texto = rango.unir(rango_compuestos(muestras, base.vidrio, 0.0));
    // Si el fondo velado y el vidrio juntos no dejan salida (el velo llego al tope), manda el
    // vidrio, como antes del velo: el ajuste llega a blanco o negro contra los compuestos.
    let corregir_texto = |c: Rgb, minimo: f64| {
        let ajustado = ajustar_rango(c, rango_texto, minimo);
        if peor_contraste(ajustado, rango_texto) >= minimo {
            ajustado
        } else {
            ajustar_rango(c, rango, minimo)
        }
    };

    // Regla 3 (y 2 si el tope no alcanzo): tintas.
    // Jerarquia: tinta_3 exige mas contraste que tinta_2 (5.0 contra 4.5), asi que sobre un fondo
    // exigente su correccion puede quedar mas fuerte que la de tinta_2. Cada escalon nunca es mas
    // suave que el de abajo: tinta >= tinta_2 >= tinta_3 en contraste contra el vidrio.
    let mas_fuerte = |a: Rgb, b: Rgb| {
        if contraste(b, base.vidrio) > contraste(a, base.vidrio) {
            b
        } else {
            a
        }
    };
    // Texto pequeno (etiquetas, notas, mono de 12 px): 5.0 contra la peor superficie (vidrio,
    // relleno y reflejo, ver `rango_superficies`) y, directo sobre el fondo velado, tambien 5.0.
    let corregir_pequeno = |c: Rgb| corregir_texto(c, MIN_TEXTO_PEQUENO);
    let tinta_3 = corregir_pequeno(tinta_3_base);
    let tinta_2 = mas_fuerte(corregir_texto(tinta_2_base, MIN_TINTA_2), tinta_3);
    let tinta = mas_fuerte(corregir_texto(tinta_base, MIN_TINTA), tinta_2);

    // Regla 4: acento, y la tinta que va encima de el. El relleno conserva el tono saturado de la
    // paleta; solo la tinta encima debe leerse. Como texto (etiquetas de 12 px, enlaces) va aparte,
    // en `acento_texto`: mismo tono y saturacion, luminosidad corregida a 5.0.
    let acento_texto = corregir_pequeno(acento_base);
    let (acento, acento_tinta) = par_boton(acento_base);

    // Regla 5: la cifra usa el acento de texto solo si se lee; si no, la tinta.
    let cifra = if peor_contraste(acento_texto, rango) >= MIN_TEXTO_PEQUENO {
        acento_texto
    } else {
        tinta
    };

    // Regla 6: estados y series.
    Tema {
        modo,
        tinta,
        tinta_2,
        tinta_3,
        vidrio: base.vidrio,
        vidrio_alfa: alfa,
        vidrio_alfa_fuerte: alfa_fuerte,
        velo: base.velo,
        velo_alfa,
        acento,
        acento_tinta,
        acento_texto,
        cifra,
        // Cifras y estados tambien se leen como texto: AA contra el peor vidrio.
        bien: corregir(BIEN, MIN_TEXTO),
        atencion: corregir(ATENCION, MIN_TEXTO),
        riesgo: corregir(RIESGO, MIN_TEXTO),
        series: SERIES.map(|c| corregir(c, MIN_GRAFICO)),
        sombra_alfa: base.sombra,
    }
}

/// Calcula el tema que se lee sobre un fondo descrito por sus muestras de color. Muestras
/// vacias dan el tema por defecto (fondo Bosque).
pub fn tema_para(muestras: &[Rgb]) -> Tema {
    tema_con_topes(muestras, ALFA_TOPE, VELO_TOPE)
}

/// Pares (nombre, valor) para `style.setProperty` en :root.
pub fn variables_css(t: &Tema) -> Vec<(String, String)> {
    let par = |n: &str, v: String| (n.to_string(), v);
    let esquema = match t.modo {
        Modo::Claro => "light",
        Modo::Oscuro => "dark",
    };
    vec![
        par("--tinta", t.tinta.hex()),
        par("--tinta-2", t.tinta_2.hex()),
        par("--tinta-3", t.tinta_3.hex()),
        par("--tinta-rgb", t.tinta.tripleta()),
        par("--vidrio-rgb", t.vidrio.tripleta()),
        par("--vidrio-alfa", format!("{:.2}", t.vidrio_alfa)),
        par(
            "--vidrio-alfa-fuerte",
            format!("{:.2}", t.vidrio_alfa_fuerte),
        ),
        par("--velo-fondo", t.velo.tripleta()),
        par("--velo-alfa", format!("{:.2}", t.velo_alfa)),
        par("--acento", t.acento.hex()),
        par("--acento-rgb", t.acento.tripleta()),
        par("--acento-tinta", t.acento_tinta.hex()),
        par("--acento-texto", t.acento_texto.hex()),
        par("--cifra", t.cifra.hex()),
        par("--bien", t.bien.hex()),
        par("--atencion", t.atencion.hex()),
        par("--riesgo", t.riesgo.hex()),
        par("--serie-1", t.series[0].hex()),
        par("--serie-2", t.series[1].hex()),
        par("--serie-3", t.series[2].hex()),
        par("--serie-4", t.series[3].hex()),
        par("--sombra-alfa", format!("{:.2}", t.sombra_alfa)),
        par("color-scheme", esquema.to_string()),
    ]
}

// ---------------------------------------------------------------------------------------------
// Fondos predefinidos
// ---------------------------------------------------------------------------------------------

/// CSS de una malla. Las medidas van en % para que se vea igual en la muestra del menu y a
/// pantalla completa.
pub fn css_de_malla(m: &Malla) -> String {
    let [(a, ax, ay), (b, bx, by), (c, cx, cy)] = m.manchas;
    format!(
        "radial-gradient(80% 70% at {ax}% {ay}%, {} 0%, transparent 70%), \
         radial-gradient(80% 70% at {bx}% {by}%, {} 0%, transparent 70%), \
         radial-gradient(65% 60% at {cx}% {cy}%, {} 0%, transparent 70%), \
         linear-gradient(160deg, {} 0%, {} 100%)",
        a.hex(),
        b.hex(),
        c.hex(),
        m.base.0.hex(),
        m.base.1.hex()
    )
}

/// Variables CSS de la malla (main.css las registra con @property y las anima).
pub fn variables_malla(m: &Malla) -> Vec<(String, String)> {
    let [(a, ax, ay), (b, bx, by), (c, cx, cy)] = m.manchas;
    let par = |k: &str, v: String| (k.to_string(), v);
    let pct = |n: u8| format!("{n}%");
    vec![
        par("--fa", a.hex()),
        par("--fb", b.hex()),
        par("--fc", c.hex()),
        par("--f1", m.base.0.hex()),
        par("--f2", m.base.1.hex()),
        par("--fax", pct(ax)),
        par("--fay", pct(ay)),
        par("--fbx", pct(bx)),
        par("--fby", pct(by)),
        par("--fcx", pct(cx)),
        par("--fcy", pct(cy)),
    ]
}

fn h(s: &str) -> Rgb {
    Rgb::desde_hex(s).unwrap_or(Rgb::new(0, 0, 0))
}

/// Arma un fondo desde su malla: las muestras son sus cinco colores mas el color medio.
fn fondo(id: &str, nombre: &str, manchas: [(&str, u8, u8); 3], base: (&str, &str)) -> Fondo {
    let malla = Malla {
        manchas: manchas.map(|(c, x, y)| (h(c), x, y)),
        base: (h(base.0), h(base.1)),
    };
    let mut muestras: Vec<Rgb> = malla.manchas.iter().map(|(c, _, _)| *c).collect();
    muestras.extend([malla.base.0, malla.base.1]);
    muestras.push(promedio(&muestras));
    Fondo {
        id: id.to_string(),
        nombre: nombre.to_string(),
        css: css_de_malla(&malla),
        muestras,
        malla: Some(malla),
    }
}

/// Los 8 fondos de la interfaz, el primero es el de Mycelium (Bosque).
pub fn fondos_predefinidos() -> Vec<Fondo> {
    let mut bosque = fondo(
        "bosque",
        "Bosque",
        [
            ("#5a4a1f", 0, 0),
            ("#33452a", 100, 100),
            ("#3a2f16", 88, 12),
        ],
        ("#15160f", "#0d0e0a"),
    );
    bosque.muestras = MUESTRAS_BOSQUE.to_vec();
    vec![
        bosque,
        fondo(
            "niebla",
            "Niebla",
            [
                ("#fff8e8", 15, 0),
                ("#dfe6d3", 100, 100),
                ("#f1e4ec", 88, 12),
            ],
            ("#f6f1e7", "#e9e2d3"),
        ),
        fondo(
            "atardecer",
            "Atardecer",
            [("#c24c17", 18, 8), ("#bf3a78", 92, 92), ("#6a3aa8", 92, 10)],
            ("#33162f", "#1a0c24"),
        ),
        fondo(
            "oceano",
            "Océano",
            [
                ("#0d7d87", 100, 0),
                ("#0b3d7a", 0, 100),
                ("#1a56a3", 25, 20),
            ],
            ("#06204f", "#021233"),
        ),
        fondo(
            "aurora",
            "Aurora",
            [
                ("#128161", 8, 100),
                ("#1b7d8a", 50, 0),
                ("#6a4cae", 100, 40),
            ],
            ("#0a0f1f", "#060814"),
        ),
        fondo(
            "arena",
            "Arena",
            [
                ("#f8efe0", 20, 0),
                ("#e2cca4", 100, 100),
                ("#f2dfcf", 85, 10),
            ],
            ("#efe3cf", "#d9c4a0"),
        ),
        fondo(
            "grafito",
            "Grafito",
            [
                ("#6c6c6a", 20, 0),
                ("#3e3e3c", 100, 100),
                ("#585856", 80, 20),
            ],
            ("#4a4a48", "#353533"),
        ),
        fondo(
            "cielo",
            "Cielo",
            [("#e8f3fd", 80, 0), ("#8ec5f0", 0, 100), ("#d8e4fb", 20, 20)],
            ("#cfe6fb", "#8ec5f0"),
        ),
    ]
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
        for malo in [
            "", "#", "#12345", "#1234567", "#gg0000", "+f+f+f", "#ñ0000", "azul",
        ] {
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
        assert!(
            contraste(r, BLANCO) >= 4.5,
            "contraste {}",
            contraste(r, BLANCO)
        );
        assert!(
            dif_tono(verde, r) <= 4.0,
            "tono {} vs {}",
            tono(verde),
            tono(r)
        );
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
        assert!(
            contraste(r, gris) >= 4.5,
            "contraste {}",
            contraste(r, gris)
        );
        // Un color con tono contra gris medio, minimo 3.
        let rojo = hex("#e5735f");
        let r2 = ajustar_para_contraste(rojo, gris, 3.0);
        assert!(contraste(r2, gris) >= 3.0);
        assert!(
            dif_tono(rojo, r2) <= 4.0,
            "tono {} vs {}",
            tono(rojo),
            tono(r2)
        );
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
        for c in [
            hex("#c3dba6"),
            hex("#3f5a2c"),
            hex("#e5735f"),
            hex("#808080"),
            NEGRO,
            BLANCO,
        ] {
            let (h, s, l) = a_hsl(c);
            let v = desde_hsl(h, s, l);
            let dr = i32::from(v.r) - i32::from(c.r);
            let dg = i32::from(v.g) - i32::from(c.g);
            let db = i32::from(v.b) - i32::from(c.b);
            assert!(
                dr.abs() <= 1 && dg.abs() <= 1 && db.abs() <= 1,
                "{c:?} -> {v:?}"
            );
        }
    }

    // ---------- reglas de tema_para ----------

    /// Lista de reglas incumplidas contra el peor compuesto de CADA muestra.
    fn violaciones(t: &Tema, muestras: &[Rgb]) -> Vec<String> {
        let mut v = Vec::new();
        let mut req = |nombre: &str, fg: Rgb, comp: Rgb, min: f64| {
            let c = contraste(fg, comp);
            if c < min {
                v.push(format!(
                    "{nombre} {} sobre {} = {c:.3} < {min}",
                    fg.hex(),
                    comp.hex()
                ));
            }
        };
        for m in veladas(t, muestras) {
            let comp = mezclar(t.vidrio, m, t.vidrio_alfa);
            req("tinta", t.tinta, comp, 7.0);
            req("tinta_2", t.tinta_2, comp, MIN_TEXTO_PEQUENO);
            req("tinta_3", t.tinta_3, comp, MIN_TEXTO_PEQUENO);
            req("acento_texto", t.acento_texto, comp, MIN_TEXTO_PEQUENO);
            req("cifra", t.cifra, comp, MIN_TEXTO_PEQUENO);
            // Estados y cifras tambien se usan como texto: AA contra el vidrio.
            req("bien", t.bien, comp, MIN_TEXTO);
            req("atencion", t.atencion, comp, MIN_TEXTO);
            req("riesgo", t.riesgo, comp, MIN_TEXTO);
            for (i, s) in t.series.iter().enumerate() {
                req(&format!("serie_{}", i + 1), *s, comp, 3.0);
            }
        }
        req("acento_tinta", t.acento_tinta, t.acento, 4.5);
        v
    }

    /// Las muestras tal como se ven con el velo de lectura puesto encima.
    fn veladas(t: &Tema, muestras: &[Rgb]) -> Vec<Rgb> {
        muestras
            .iter()
            .map(|m| mezclar(t.velo, *m, t.velo_alfa))
            .collect()
    }

    /// Reglas del texto que va DIRECTO sobre el fondo (sin vidrio), sobre cada muestra velada.
    fn violaciones_sobre_fondo(t: &Tema, muestras: &[Rgb]) -> Vec<String> {
        let mut v = Vec::new();
        for m in veladas(t, muestras) {
            for (nombre, fg, min) in [
                ("tinta", t.tinta, 7.0),
                ("tinta_2", t.tinta_2, 4.5),
                ("tinta_3", t.tinta_3, MIN_TEXTO_PEQUENO),
                ("acento_texto", t.acento_texto, MIN_TEXTO_PEQUENO),
            ] {
                let c = contraste(fg, m);
                if c < min {
                    v.push(format!(
                        "{nombre} {} sobre fondo {} = {c:.3} < {min}",
                        fg.hex(),
                        m.hex()
                    ));
                }
            }
        }
        v
    }

    /// Independiente del algoritmo: el velo de opacidad `pct` (centesimas) es FACTIBLE si la tinta
    /// extrema del modo (blanco puro en Oscuro, negro puro en Claro) llega a MIN_TINTA sobre cada
    /// muestra velada.
    fn factible(modo: Modo, muestras: &[Rgb], velo: Rgb, pct: u32) -> bool {
        let extrema = match modo {
            Modo::Oscuro => BLANCO,
            Modo::Claro => NEGRO,
        };
        muestras
            .iter()
            .all(|m| contraste(extrema, mezclar(velo, *m, pct as f32 / 100.0)) >= MIN_TINTA)
    }

    fn fondos_sinteticos() -> Vec<(&'static str, Vec<Rgb>)> {
        let ruido: Vec<Rgb> = (0..30)
            .map(|i| {
                if i % 2 == 0 {
                    hex("#f5f5f5")
                } else {
                    hex("#101010")
                }
            })
            .collect();
        vec![
            ("negro", vec![NEGRO]),
            ("blanco", vec![BLANCO]),
            ("gris 50", vec![hex("#808080")]),
            ("gris medio", vec![hex("#8a8a88")]),
            ("naranja", vec![hex("#e8743f")]),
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
            assert!(
                t.vidrio_alfa <= 0.94 + 1e-6,
                "{nombre}: alfa {}",
                t.vidrio_alfa
            );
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

    /// Superficies reales sobre las que se pinta texto, para una muestra de la malla ya velada:
    /// vidrio normal y fuerte, y cada uno con la capa de relleno (chips, nodos, filas) encima.
    /// En modo oscuro suma ademas el reflejo blanco de la tarjeta (dos radiales de 0.08 y 0.06 que
    /// se pueden solapar) con y sin relleno.
    fn superficies_reales(t: &Tema, velada: Rgb) -> Vec<(String, Rgb)> {
        let mut v = Vec::new();
        for (nom, alfa) in [
            ("vidrio", t.vidrio_alfa),
            ("vidrio fuerte", t.vidrio_alfa_fuerte),
        ] {
            let vidrio = mezclar(t.vidrio, velada, alfa);
            let mut bases = vec![(nom.to_string(), vidrio)];
            if t.modo == Modo::Oscuro {
                bases.push((format!("{nom} con reflejo"), mezclar(BLANCO, vidrio, 0.08)));
            }
            for (n, s) in bases {
                for (rn, ra) in [("", 0.0), (" con relleno", 0.06), (" con relleno-2", 0.10)] {
                    let sobre = if ra == 0.0 {
                        s
                    } else {
                        mezclar(t.tinta, s, ra)
                    };
                    v.push((format!("{n}{rn}"), sobre));
                }
            }
        }
        v
    }

    #[test]
    fn el_texto_se_lee_5_a_1_contra_la_peor_superficie_en_los_8_fondos() {
        let mut errores = Vec::new();
        for f in fondos_predefinidos() {
            let t = tema_para(&f.muestras);
            for velada in veladas(&t, &f.muestras) {
                for (sup, color) in superficies_reales(&t, velada) {
                    for (nombre, fg) in [
                        ("tinta", t.tinta),
                        ("tinta_2", t.tinta_2),
                        ("tinta_3", t.tinta_3),
                        ("acento_texto", t.acento_texto),
                        ("cifra", t.cifra),
                    ] {
                        let c = contraste(fg, color);
                        if c < MIN_TEXTO_PEQUENO {
                            errores.push(format!(
                                "{}: {nombre} {} sobre {sup} {} = {c:.2}",
                                f.id,
                                fg.hex(),
                                color.hex()
                            ));
                        }
                    }
                }
            }
        }
        assert!(errores.is_empty(), "{} fallos: {errores:#?}", errores.len());
    }

    #[test]
    fn umbrales_de_texto_en_los_8_fondos_predefinidos() {
        let fondos = fondos_predefinidos();
        assert_eq!(fondos.len(), 8);
        let mut hubo_claro = false;
        for f in fondos {
            let t = tema_para(&f.muestras);
            // Peor vidrio: el normal y el fuerte, sobre cada muestra velada.
            let mut errores = Vec::new();
            for m in veladas(&t, &f.muestras) {
                for alfa in [t.vidrio_alfa, t.vidrio_alfa_fuerte] {
                    let comp = mezclar(t.vidrio, m, alfa);
                    let mut req = |nombre: &str, fg: Rgb, min: f64| {
                        let c = contraste(fg, comp);
                        if c < min {
                            errores.push(format!("{nombre} {c:.3} < {min} (alfa {alfa})"));
                        }
                    };
                    req("bien", t.bien, MIN_TEXTO);
                    req("atencion", t.atencion, MIN_TEXTO);
                    req("riesgo", t.riesgo, MIN_TEXTO);
                    req("tinta_3", t.tinta_3, MIN_TEXTO_PEQUENO);
                    req("acento_texto", t.acento_texto, MIN_TEXTO_PEQUENO);
                    req("tinta_2", t.tinta_2, MIN_TEXTO_PEQUENO);
                    req("cifra", t.cifra, MIN_TEXTO_PEQUENO);
                }
            }
            hubo_claro |= t.modo == Modo::Claro;
            assert!(errores.is_empty(), "{}: {errores:#?}", f.id);
        }
        assert!(hubo_claro, "al menos un predefinido es claro");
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
        let ruido = fondos_sinteticos()
            .pop()
            .map(|(_, m)| m)
            .unwrap_or_default();
        assert_eq!(tema_para(&ruido).modo, Modo::Oscuro);
    }

    #[test]
    fn regla_2_alfa_inicial_paso_y_fuerte() {
        // Negro: el vidrio oscuro ya cumple con el alfa inicial de 0.30.
        let t = tema_para(&[NEGRO]);
        assert!(
            (t.vidrio_alfa - 0.30).abs() < 1e-6,
            "alfa {}",
            t.vidrio_alfa
        );
        assert!((t.vidrio_alfa_fuerte - 0.52).abs() < 1e-6);
        // Blanco: el vidrio claro ya cumple con 0.40.
        let b = tema_para(&[BLANCO]);
        assert!(
            (b.vidrio_alfa - 0.40).abs() < 1e-6,
            "alfa {}",
            b.vidrio_alfa
        );
        // Caso exigente: el alfa subio en pasos de 0.02 y respeta el tope.
        for (_, m) in fondos_sinteticos() {
            let t = tema_para(&m);
            let pasos = (t.vidrio_alfa * 100.0).round() as i32;
            assert_eq!(
                pasos % 2,
                0,
                "alfa {} no cae en pasos de 0.02",
                t.vidrio_alfa
            );
            let esperado = (t.vidrio_alfa + 0.22).min(0.97);
            assert!((t.vidrio_alfa_fuerte - esperado).abs() < 1e-6);
            assert!(t.vidrio_alfa_fuerte <= 0.97 + 1e-6);
        }
    }

    #[test]
    fn regla_2_alfa_es_el_minimo_que_cumple() {
        // Con el mismo velo, un paso menos de vidrio deja a la tinta extrema del modo (blanco o
        // negro puro) por debajo de MIN_SUPERFICIE contra la peor superficie (o ya estaba en el
        // alfa inicial, o llego al tope).
        for (nombre, muestras) in fondos_sinteticos() {
            let t = tema_para(&muestras);
            let inicial = if t.modo == Modo::Oscuro { 0.30 } else { 0.40 };
            if t.vidrio_alfa <= inicial + 1e-6 || t.vidrio_alfa >= ALFA_TOPE - 1e-6 {
                continue;
            }
            let extrema = match t.modo {
                Modo::Oscuro => BLANCO,
                Modo::Claro => NEGRO,
            };
            let menor = t.vidrio_alfa - 0.02;
            let rango =
                rango_superficies(&veladas(&t, &muestras), t.vidrio, menor, t.modo, extrema);
            assert!(
                peor_contraste(extrema, rango) < MIN_SUPERFICIE,
                "{nombre}: el alfa {menor} ya cumplia"
            );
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
            assert!(
                c2 <= c1 + 1e-9 && c3 <= c2 + 1e-9,
                "{nombre}: {c1} {c2} {c3}"
            );
        }
    }

    #[test]
    fn regla_4_acento_y_su_tinta() {
        let oscuro = tema_para(&[NEGRO]);
        let claro = tema_para(&[BLANCO]);
        // Sin color en el fondo, el acento es el coral de firma.
        assert!(dif_tono(oscuro.acento, hex("#ff6b4a")) <= 6.0);
        assert!(dif_tono(claro.acento, hex("#d6391a")) <= 6.0);
        for (_, m) in fondos_sinteticos() {
            let t = tema_para(&m);
            assert!(contraste(t.acento_tinta, t.acento) >= 4.5);
        }
        // acento_tinta es la clara o la oscura, la que menos mueve el relleno; el contraste
        // (con y sin brillo) lo exige la prueba del boton.
        assert!(luminancia(oscuro.acento_tinta) < luminancia(oscuro.acento));
        assert!(contraste(claro.acento_tinta, claro.acento) >= MIN_BOTON);
    }

    #[test]
    fn la_escalera_de_tintas_conserva_jerarquia_en_los_8_fondos() {
        for f in fondos_predefinidos() {
            let t = tema_para(&f.muestras);
            let (l1, l2, l3) = (
                luminancia(t.tinta),
                luminancia(t.tinta_2),
                luminancia(t.tinta_3),
            );
            match t.modo {
                Modo::Oscuro => {
                    assert!(l1 >= l2 && l2 >= l3, "{}: {l1} {l2} {l3}", f.id);
                    assert!(l1 - l3 >= 0.15, "{}: tinta_3 casi igual a tinta", f.id);
                }
                Modo::Claro => {
                    assert!(l1 <= l2 && l2 <= l3, "{}: {l1} {l2} {l3}", f.id);
                    assert!(l3 - l1 >= 0.03, "{}: tinta_3 casi igual a tinta", f.id);
                }
            }
        }
    }

    #[test]
    fn el_acento_de_relleno_conserva_saturacion_y_el_de_texto_se_lee() {
        for f in fondos_predefinidos() {
            let t = tema_para(&f.muestras);
            // El relleno es el acento de la paleta; solo se oscurece o aclara lo minimo para que la
            // tinta del boton llegue a 5.0 (mismo tono y saturacion).
            let base = acento_para(&f.muestras, t.modo);
            assert!(dif_tono(t.acento, base) <= 4.0, "{}", f.id);
            if contraste_boton(par_boton(base).1, base) >= MIN_BOTON {
                assert_eq!(t.acento, base, "{}", f.id);
            }
            let (_, s, _) = a_hsl(t.acento);
            assert!(s >= 0.35, "{}: acento de relleno apagado ({s:.2})", f.id);
            let croma =
                |c: Rgb| i32::from(c.r.max(c.g).max(c.b)) - i32::from(c.r.min(c.g).min(c.b));
            assert!(croma(t.acento) >= 90, "{}: croma {}", f.id, croma(t.acento));
            assert!(contraste(t.acento_tinta, t.acento) >= MIN_TEXTO, "{}", f.id);
            // El acento de texto conserva el tono y se lee 5.0 contra la peor superficie.
            assert!(dif_tono(t.acento_texto, t.acento) <= 8.0, "{}", f.id);
            for velada in veladas(&t, &f.muestras) {
                for (sup, color) in superficies_reales(&t, velada) {
                    let c = contraste(t.acento_texto, color);
                    assert!(
                        c >= MIN_TEXTO_PEQUENO,
                        "{}: acento_texto sobre {sup} = {c:.2}",
                        f.id
                    );
                }
            }
        }
    }

    #[test]
    fn el_texto_del_boton_se_lee_5_a_1_con_y_sin_brillo_en_los_8_fondos() {
        for f in fondos_predefinidos() {
            let t = tema_para(&f.muestras);
            let sin = contraste(t.acento_tinta, t.acento);
            let con = contraste(t.acento_tinta, mezclar(BLANCO, t.acento, BRILLO_BOTON));
            assert!(sin >= MIN_BOTON, "{}: sin brillo {sin:.2}", f.id);
            assert!(con >= MIN_BOTON, "{}: con brillo {con:.2}", f.id);
        }
    }

    #[test]
    fn el_ajuste_del_relleno_del_boton_conserva_tono_y_saturacion() {
        for f in fondos_predefinidos() {
            let t = tema_para(&f.muestras);
            let base = acento_para(&f.muestras, t.modo);
            assert!(dif_tono(t.acento, base) <= 4.0, "{}: tono movido", f.id);
            let (_, s0, _) = a_hsl(base);
            let (_, s1, _) = a_hsl(t.acento);
            assert!(
                (s0 - s1).abs() <= 0.05,
                "{}: saturacion {s0:.2} a {s1:.2}",
                f.id
            );
        }
    }

    #[test]
    fn regla_5_cifra_elige_acento_solo_si_se_lee() {
        for (nombre, muestras) in fondos_sinteticos() {
            let t = tema_para(&muestras);
            assert!(t.cifra == t.tinta || t.cifra == t.acento_texto, "{nombre}");
            let peor = veladas(&t, &muestras)
                .iter()
                .map(|m| contraste(t.acento_texto, mezclar(t.vidrio, *m, t.vidrio_alfa)))
                .fold(f64::MAX, f64::min);
            if peor >= MIN_TEXTO_PEQUENO {
                assert_eq!(t.cifra, t.acento_texto, "{nombre}");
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
        // (Un tope mas bajo en la foto ruidosa seria imposible incluso con blanco puro.)
        for (nombre, muestras) in fondos_sinteticos() {
            // Sin velo (tope 0): aqui se prueba solo el vidrio mas el ajuste de color.
            let t = tema_con_topes(&muestras, 0.80, 0.0);
            assert!(
                t.vidrio_alfa <= 0.80 + 1e-6,
                "{nombre}: alfa {}",
                t.vidrio_alfa
            );
            let v = violaciones(&t, &muestras);
            assert!(v.is_empty(), "{nombre} tope 0.80: {v:#?}");
        }
        // Gris medio con tope 0.45 y sin velo: la peor superficie (vidrio, relleno y reflejo) no
        // llega a MIN_SUPERFICIE ni con ese tope, asi que el vidrio se queda en el tope y la tinta
        // suave se corrige por ajuste.
        let gris = [hex("#808080")];
        let t = tema_con_topes(&gris, 0.45, 0.0);
        assert!(
            (t.vidrio_alfa - 0.45).abs() < 1e-6,
            "alfa {}",
            t.vidrio_alfa
        );
        let v = violaciones(&t, &gris);
        assert!(v.is_empty(), "gris tope 0.45: {v:#?}");
        let sin_ajustar = mezclar(TINTA_CLARA, VIDRIO_OSCURO, PESO_TINTA_3);
        assert_ne!(t.tinta_3, sin_ajustar, "tinta_3 debio corregirse");
        // Con un tope todavia mas bajo (0.34) el alfa se queda en el tope y el ajuste
        // llega al maximo posible: blanco puro.
        let corto = tema_con_topes(&gris, 0.34, 0.0);
        assert!((corto.vidrio_alfa - 0.34).abs() < 1e-6);
        assert_eq!(corto.tinta, BLANCO);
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
                    Rgb::new(
                        (v & 255) as u8,
                        ((v >> 8) & 255) as u8,
                        ((v >> 16) & 255) as u8,
                    )
                })
                .collect();
            let t = tema_para(&muestras);
            let v = violaciones(&t, &muestras);
            assert!(v.is_empty(), "caso {caso} {muestras:?}: {v:#?}");
            let v = violaciones_sobre_fondo(&t, &muestras);
            assert!(v.is_empty(), "caso {caso} sobre fondo {muestras:?}: {v:#?}");
        }
    }

    /// Todos los casos de lectura: fondos predefinidos y sinteticos (incluye gris medio puro,
    /// naranja y la mezcla alternada de claros y oscuros).
    fn casos_de_lectura() -> Vec<(String, Vec<Rgb>)> {
        let mut casos: Vec<(String, Vec<Rgb>)> = fondos_predefinidos()
            .into_iter()
            .map(|f| (f.id, f.muestras))
            .collect();
        casos.extend(
            fondos_sinteticos()
                .into_iter()
                .map(|(n, m)| (n.to_string(), m)),
        );
        casos
    }

    #[test]
    fn el_texto_sobre_el_fondo_desnudo_se_lee_en_todos_los_fondos() {
        for (nombre, muestras) in casos_de_lectura() {
            let t = tema_para(&muestras);
            let v = violaciones_sobre_fondo(&t, &muestras);
            assert!(v.is_empty(), "{nombre} (velo {}): {v:#?}", t.velo_alfa);
        }
    }

    #[test]
    fn velo_alfa_en_pasos_de_dos_centesimas_y_con_tope() {
        for (nombre, muestras) in casos_de_lectura() {
            let t = tema_para(&muestras);
            let pct = (t.velo_alfa * 100.0).round() as i32;
            assert_eq!(pct % 2, 0, "{nombre}: velo {} fuera de paso", t.velo_alfa);
            assert!(t.velo_alfa >= 0.0 && t.velo_alfa <= 0.72 + 1e-6, "{nombre}");
        }
    }

    #[test]
    fn velo_es_casi_negro_en_oscuro_y_casi_blanco_en_claro() {
        for (nombre, muestras) in casos_de_lectura() {
            let t = tema_para(&muestras);
            match t.modo {
                Modo::Oscuro => assert!(luminancia(t.velo) < 0.01, "{nombre}"),
                Modo::Claro => assert!(luminancia(t.velo) > 0.9, "{nombre}"),
            }
        }
    }

    #[test]
    fn velo_es_el_minimo_que_hace_factible_la_tinta_extrema() {
        for (nombre, muestras) in casos_de_lectura() {
            let t = tema_para(&muestras);
            let pct = (t.velo_alfa * 100.0).round() as u32;
            if pct < 72 {
                // No llego al tope: ese alfa hace factible la tinta extrema (7 sobre cada muestra).
                assert!(
                    factible(t.modo, &muestras, t.velo, pct),
                    "{nombre}: el velo {} no es factible",
                    t.velo_alfa
                );
            }
            // En los predefinidos el vidrio basta, asi que el velo es el minimo de lectura. En fondos
            // muy exigentes (foto ruidosa) la pareja velo y vidrio puede pedir mas velo.
            let predefinido = fondos_predefinidos().iter().any(|f| f.id == nombre);
            if pct > 0 && predefinido {
                assert!(
                    !factible(t.modo, &muestras, t.velo, pct - 2),
                    "{nombre}: con un paso menos ({}) ya era factible",
                    t.velo_alfa - 0.02
                );
            }
        }
    }

    #[test]
    fn cada_preset_tiene_un_velo_de_030_o_menos() {
        for f in fondos_predefinidos() {
            let t = tema_para(&f.muestras);
            assert!(
                t.velo_alfa <= 0.30 + 1e-6,
                "{}: velo {} apaga la malla",
                f.id,
                t.velo_alfa
            );
        }
    }

    #[test]
    fn presets_claros_con_tinta_oscura_factible_no_llevan_velo() {
        for f in fondos_predefinidos() {
            let t = tema_para(&f.muestras);
            if t.modo == Modo::Claro && factible(t.modo, &f.muestras, t.velo, 0) {
                assert_eq!(t.velo_alfa, 0.0, "{}", f.id);
            }
        }
        for id in ["niebla", "arena", "cielo"] {
            assert_eq!(tema_de(id).velo_alfa, 0.0, "{id}");
        }
    }

    #[test]
    fn las_tintas_se_corrigen_hacia_la_extrema_conservando_el_tono() {
        for f in fondos_predefinidos() {
            let t = tema_para(&f.muestras);
            let base = base_de(t.modo);
            let base_acento = acento_para(&f.muestras, t.modo);
            assert!(
                dif_tono(t.acento, base_acento) <= 4.0,
                "{}: el relleno cambio de tono",
                f.id
            );
            assert!(
                dif_tono(t.acento_texto, base_acento) <= 8.0,
                "{}: acento_texto cambio de tono",
                f.id
            );
            for (nombre, ajustado, original) in [
                ("tinta", t.tinta, base.tinta),
                (
                    "tinta_2",
                    t.tinta_2,
                    mezclar(base.tinta, base.vidrio, PESO_TINTA_2),
                ),
                (
                    "tinta_3",
                    t.tinta_3,
                    mezclar(base.tinta, base.vidrio, PESO_TINTA_3),
                ),
            ] {
                // Hacia la extrema: nunca mas cerca del fondo que el color base.
                let (lum_a, lum_o) = (luminancia(ajustado), luminancia(original));
                match t.modo {
                    Modo::Oscuro => assert!(lum_a >= lum_o - 1e-9, "{} {nombre}", f.id),
                    Modo::Claro => assert!(lum_a <= lum_o + 1e-9, "{} {nombre}", f.id),
                }
            }
        }
    }

    fn principal(f: &Fondo) -> Rgb {
        let m = f.malla.as_ref().expect("malla");
        let croma = |c: Rgb| i32::from(c.r.max(c.g).max(c.b)) - i32::from(c.r.min(c.g).min(c.b));
        m.manchas
            .iter()
            .map(|(c, _, _)| *c)
            .max_by_key(|c| croma(*c))
            .expect("manchas")
    }

    fn preset(id: &str) -> Fondo {
        fondos_predefinidos()
            .into_iter()
            .find(|f| f.id == id)
            .expect(id)
    }

    #[test]
    fn atardecer_conserva_croma_naranja_magenta_y_violeta() {
        let f = preset("atardecer");
        let (h, s, _) = a_hsl(principal(&f));
        assert!(s >= 0.55, "mancha principal apagada (saturacion {s:.2})");
        assert!(
            (10.0..=35.0).contains(&h),
            "la principal ya no es naranja ({h:.0})"
        );
        let manchas = f.malla.as_ref().expect("malla").manchas;
        let (hm, sm, _) = a_hsl(manchas[1].0);
        let (hv, sv, _) = a_hsl(manchas[2].0);
        assert!(
            (310.0..=345.0).contains(&hm) && sm >= 0.45,
            "magenta {hm:.0} {sm:.2}"
        );
        assert!(
            (260.0..=290.0).contains(&hv) && sv >= 0.45,
            "violeta {hv:.0} {sv:.2}"
        );
    }

    #[test]
    fn cielo_conserva_el_tono_azul_en_su_mancha_principal() {
        let (h, s, _) = a_hsl(principal(&preset("cielo")));
        assert!((190.0..=220.0).contains(&h), "tono {h:.0}");
        assert!(s >= 0.5, "saturacion {s:.2}");
    }

    #[test]
    fn grafito_sigue_siendo_gris_oscuro_y_los_presets_con_color_conservan_croma() {
        let g = preset("grafito");
        assert_eq!(tema_para(&g.muestras).modo, Modo::Oscuro);
        for (c, _, _) in g.malla.as_ref().expect("malla").manchas {
            let (_, s, _) = a_hsl(c);
            assert!(s <= 0.10, "grafito debe ser neutro ({})", c.hex());
        }
        for id in ["oceano", "aurora"] {
            let (_, s, _) = a_hsl(principal(&preset(id)));
            assert!(s >= 0.55, "{id}: mancha principal apagada ({s:.2})");
        }
    }

    #[test]
    fn velo_es_cero_donde_ya_se_cumple_sin_velo() {
        // Sin muestras con luz propia no hace falta velo.
        assert_eq!(tema_para(&[NEGRO]).velo_alfa, 0.0);
        assert_eq!(tema_para(&[BLANCO]).velo_alfa, 0.0);
        assert_eq!(tema_para(&[hex("#fffaf0")]).velo_alfa, 0.0);
        // Azul marino profundo: la tinta crema ya se lee sin tocar el fondo.
        assert_eq!(tema_para(&[hex("#0a1a5c")]).velo_alfa, 0.0);
    }

    #[test]
    fn velo_no_es_mayor_en_un_fondo_mas_oscuro_del_mismo_tono() {
        let gris_claro = tema_para(&[hex("#8a8a88")]);
        let gris_oscuro = tema_para(&[hex("#3a3a38")]);
        assert!(gris_oscuro.velo_alfa <= gris_claro.velo_alfa);
    }

    #[test]
    fn velo_con_tope_cero_no_oculta_nada_y_el_ajuste_de_color_cubre() {
        for (nombre, muestras) in casos_de_lectura() {
            let t = tema_con_topes(&muestras, ALFA_TOPE, 0.0);
            assert_eq!(t.velo_alfa, 0.0, "{nombre}");
            let v = violaciones(&t, &muestras);
            assert!(v.is_empty(), "{nombre}: {v:#?}");
        }
    }

    #[test]
    fn las_muestras_de_los_predefinidos_incluyen_los_extremos_de_la_malla() {
        for f in fondos_predefinidos() {
            let m = f.malla.expect("malla");
            for (color, _, _) in m.manchas {
                assert!(f.muestras.contains(&color), "{}: falta mancha", f.id);
            }
            assert!(f.muestras.contains(&m.base.0), "{}: falta base 1", f.id);
            assert!(f.muestras.contains(&m.base.1), "{}: falta base 2", f.id);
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
                "--velo-fondo",
                "--velo-alfa",
                "--acento",
                "--acento-rgb",
                "--acento-tinta",
                "--acento-texto",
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
            "--tinta",
            "--tinta-2",
            "--tinta-3",
            "--acento",
            "--acento-tinta",
            "--acento-texto",
            "--cifra",
            "--bien",
            "--atencion",
            "--riesgo",
            "--serie-1",
            "--serie-2",
            "--serie-3",
            "--serie-4",
        ] {
            let v = valor(n).unwrap_or_default();
            assert!(es_hex(&v), "{n} = {v:?}");
        }
        assert_eq!(valor("--tinta"), Some(t.tinta.hex()));
        assert_eq!(valor("--tinta-rgb"), Some(t.tinta.tripleta()));
        assert_eq!(valor("--vidrio-rgb"), Some(t.vidrio.tripleta()));
        assert_eq!(valor("--acento-rgb"), Some(t.acento.tripleta()));
        assert_eq!(valor("--serie-3"), Some(t.series[2].hex()));
        assert_eq!(
            valor("--vidrio-alfa"),
            Some(format!("{:.2}", t.vidrio_alfa))
        );
        assert_eq!(
            valor("--vidrio-alfa-fuerte"),
            Some(format!("{:.2}", t.vidrio_alfa_fuerte))
        );
        assert_eq!(valor("--velo-fondo"), Some(t.velo.tripleta()));
        assert_eq!(valor("--velo-alfa"), Some(format!("{:.2}", t.velo_alfa)));
        assert_eq!(valor("--sombra-alfa"), Some("0.45".to_string()));
        assert_eq!(valor("color-scheme"), Some("dark".to_string()));
        let claro = variables_css(&tema_para(&[BLANCO]));
        let cs = claro
            .iter()
            .find(|(k, _)| k == "color-scheme")
            .map(|(_, v)| v.as_str());
        assert_eq!(cs, Some("light"));
        let sombra = claro
            .iter()
            .find(|(k, _)| k == "--sombra-alfa")
            .map(|(_, v)| v.as_str());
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
        for esperado in [
            "bosque",
            "niebla",
            "atardecer",
            "oceano",
            "aurora",
            "arena",
            "grafito",
            "cielo",
        ] {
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

    // ---------- acento que resalta y fondos que se transforman ----------

    fn tema_de(id: &str) -> Tema {
        let f = fondos_predefinidos()
            .into_iter()
            .find(|f| f.id == id)
            .expect(id);
        tema_para(&f.muestras)
    }

    fn es_verde(c: Rgb) -> bool {
        let h = tono(c);
        (70.0..=170.0).contains(&h)
    }

    #[test]
    fn acento_resalta_sobre_todos_los_fondos() {
        let mut casos: Vec<(String, Vec<Rgb>)> = fondos_predefinidos()
            .into_iter()
            .map(|f| (f.id, f.muestras))
            .collect();
        casos.extend(
            fondos_sinteticos()
                .into_iter()
                .map(|(n, m)| (n.to_string(), m)),
        );
        for (nombre, muestras) in casos {
            let t = tema_para(&muestras);
            let (_, s, _) = a_hsl(t.acento);
            assert!(s >= 0.5, "{nombre}: acento apagado (saturacion {s:.2})");
            assert!(
                !es_verde(t.acento),
                "{nombre}: acento verde ({:.0} grados)",
                tono(t.acento)
            );
            assert!(luminancia(t.acento) >= 0.06, "{nombre}: acento casi negro");
        }
    }

    #[test]
    fn acento_se_aleja_del_tono_del_fondo() {
        for id in ["bosque", "atardecer", "oceano", "aurora"] {
            let f = fondos_predefinidos()
                .into_iter()
                .find(|f| f.id == id)
                .expect(id);
            let dominante = tono_dominante(&f.muestras).expect("fondo con color");
            let t = tema_para(&f.muestras);
            let d = (tono(t.acento) - dominante).abs();
            let d = d.min(360.0 - d);
            assert!(d >= 90.0, "{id}: acento a {d:.0} grados del fondo");
        }
    }

    #[test]
    fn el_acento_cambia_con_el_fondo() {
        assert!(dif_tono(tema_de("bosque").acento, tema_de("atardecer").acento) >= 60.0);
        assert!(dif_tono(tema_de("oceano").acento, tema_de("atardecer").acento) >= 60.0);
    }

    #[test]
    fn fondos_predefinidos_tienen_malla_que_se_transforma() {
        for f in fondos_predefinidos() {
            let m = f
                .malla
                .as_ref()
                .unwrap_or_else(|| panic!("{} sin malla", f.id));
            assert_eq!(f.css, css_de_malla(m), "{}: el css sale de la malla", f.id);
            let vars = variables_malla(m);
            let nombres: Vec<&str> = vars.iter().map(|(k, _)| k.as_str()).collect();
            assert_eq!(
                nombres,
                [
                    "--fa", "--fb", "--fc", "--f1", "--f2", "--fax", "--fay", "--fbx", "--fby",
                    "--fcx", "--fcy"
                ],
                "{}",
                f.id
            );
            for (color, _, _) in m.manchas {
                assert!(
                    f.muestras.contains(&color),
                    "{}: la muestra incluye cada mancha",
                    f.id
                );
            }
            assert!(vars[5].1.ends_with('%'));
        }
        assert_eq!(
            fondos_predefinidos()
                .iter()
                .find(|f| f.id == "oceano")
                .map(|f| f.nombre.as_str()),
            Some("Océano")
        );
    }
}
