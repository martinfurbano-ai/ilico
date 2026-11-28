//! Archivos markdown que deja el onboarding, con el formato que el AI Brain Starter ya lee.
//!
//! Lo que producen la entrevista, el mapa y los permisos se guarda como archivos que el starter
//! reconoce: CLAUDE.md con la sección "Yo", "Gente" y "Herramientas que uso", Home/About Me.md,
//! una ficha CRM por persona (type: person) y una decisión con el frontmatter del schema de
//! decisión y la procedencia tipada (source_type, source_id, captured_at, confidence,
//! last_verified, freshness_days). Todo son funciones puras: reciben referencias y devuelven
//! archivos nuevos.

use crate::fecha::Fecha;
use crate::model::{
    ArchivoCerebro, Area, Cliente, Corpus, EstadoRegla, Etapa, Factura, Fuente, Nivel, Persona,
    Registro, ReglaCompartir,
};

const EMPRESA_DEFECTO: &str = "Andina Alimentos";
const NOMBRE_SOFIA: &str = "Sofía";
const HONGUITO_PERMISOS: &str = "Amanita";
const DIAS_FRESCURA: u32 = 30;
const MAX_PROCEDENCIA: usize = 3;
const MAX_SENALES: usize = 4;
const DESCUENTO_PEDIDO_PCT: u8 = 8;
const DESCUENTO_OFERTA_PCT: u8 = 5;
const PREGUNTA_DECIDE: u8 = 1;
const PREGUNTA_GENTE: u8 = 2;
const PREGUNTA_FUENTES: u8 = 3;
const PREGUNTA_TIEMPO: u8 = 4;
const PREGUNTA_PRIVADO: u8 = 5;
const DECIDE_DEFECTO: &str = "precios y descuentos, seguimiento de clientes, visitas y metas";
const TIEMPO_DEFECTO: &str =
    "perseguir respuestas, preparar visitas, pedir aprobaciones de descuento y buscar precios";
const PRIVADO_DEFECTO: &str = "nómina y salarios";
const RAYA_LARGA: char = '\u{2014}';
const RAYA_MEDIA: char = '\u{2013}';

const RUTA_CLAUDE: &str = "CLAUDE.md";
const RUTA_ABOUT: &str = "Home/About Me.md";
const RUTA_MAPA: &str = "Mapa/Dónde vive cada cosa.md";

struct InfoFuente {
    fuente: Fuente,
    nombre: &'static str,
    ubicacion: &'static str,
    dueno: &'static str,
    honguito: &'static str,
    uso: &'static str,
}

/// Orden canónico: el resultado no depende del orden en que lleguen las fuentes.
const FUENTES: [InfoFuente; 7] = [
    InfoFuente {
        fuente: Fuente::Gmail,
        nombre: "Gmail",
        ubicacion: "ventas@andina.co y laura@andina.co (12.480 correos)",
        dueno: "Sofía y Laura",
        honguito: "Truffle",
        uso: "Acuerdos con clientes, propuestas y seguimiento",
    },
    InfoFuente {
        fuente: Fuente::WhatsApp,
        nombre: "WhatsApp",
        ubicacion: "Grupos de clientes y de bodega",
        dueno: "Sofía y Diego",
        honguito: "Truffle",
        uso: "Pedidos y respuestas rápidas de clientes",
    },
    InfoFuente {
        fuente: Fuente::Drive,
        nombre: "Google Drive",
        ubicacion: "Ventas, Finanzas, Legal y Personas (1.204 archivos)",
        dueno: "Laura",
        honguito: "Celia",
        uso: "Precios, cartera, contratos y manual del colaborador",
    },
    InfoFuente {
        fuente: Fuente::Calendar,
        nombre: "Google Calendar",
        ubicacion: "Calendarios de Laura y del comité",
        dueno: "Laura",
        honguito: "Celia",
        uso: "Comité, visitas y llamadas",
    },
    InfoFuente {
        fuente: Fuente::Slack,
        nombre: "Slack",
        ubicacion: "#ventas, #bodega y #general",
        dueno: "Sofía (#ventas) y Diego (#bodega)",
        honguito: "Bolete",
        uso: "Entregas y avisos del equipo",
    },
    InfoFuente {
        fuente: Fuente::Reunion,
        nombre: "Reuniones",
        ubicacion: "186 reuniones transcritas",
        dueno: "Laura",
        honguito: "Celia",
        uso: "Actas y decisiones del comité",
    },
    InfoFuente {
        fuente: Fuente::Zoom,
        nombre: "Zoom",
        ubicacion: "Reuniones de Zoom de Sofía",
        dueno: "Sofía",
        honguito: "Celia",
        uso: "Que Celia escuche tus reuniones y deje el acta",
    },
];

struct InternoDef {
    nombre: &'static str,
    rol: &'static str,
    area: Area,
    honguito: &'static str,
    lleva: &'static str,
}

const INTERNOS: [InternoDef; 3] = [
    InternoDef {
        nombre: "Martín",
        rol: "Finanzas",
        area: Area::Finanzas,
        honguito: "Reishi",
        lleva: "La cartera, los márgenes y el sí a los descuentos de clientes con saldo.",
    },
    InternoDef {
        nombre: "Diego",
        rol: "Operaciones",
        area: Area::Operaciones,
        honguito: "Bolete",
        lleva: "Las entregas y la bodega (Slack #bodega).",
    },
    InternoDef {
        nombre: "Laura",
        rol: "Fundadora de Andina Alimentos",
        area: Area::Direccion,
        honguito: "Celia",
        lleva: "El espacio de la empresa, las fuentes conectadas y el comité.",
    },
];

struct ClaveDef {
    contacto: &'static str,
    empresa: &'static str,
    rol: &'static str,
    etapa: Etapa,
    valor: u64,
    ultimo: Fecha,
    canal: Fuente,
    prioridad: &'static str,
    siguiente: &'static str,
}

const CLIENTES_CLAVE: [ClaveDef; 2] = [
    ClaveDef {
        contacto: "Paula Ríos",
        empresa: "Hotel Casa Verde",
        rol: "Compras",
        etapa: Etapa::Negociacion,
        valor: 24_000_000,
        ultimo: Fecha::new(2026, 11, 23),
        canal: Fuente::Gmail,
        prioridad: "high",
        siguiente: "Compara con su proveedor hasta el 4 de diciembre de 2026. Cerrar antes con el precio de lista de $46.000 el kilo y entrega los martes.",
    },
    ClaveDef {
        contacto: "Martín Rey",
        empresa: "Café Altura",
        rol: "Gerente",
        etapa: Etapa::Ganado,
        valor: 0,
        ultimo: Fecha::new(2026, 11, 20),
        canal: Fuente::WhatsApp,
        prioridad: "high",
        siguiente: "Pidió 8 % de descuento el 20 de noviembre. Decidir en Decisiones/2026-11-23 Descuento Café Altura.",
    },
];

/// Qué ve Ventas de la cartera de Finanzas, según las reglas de permisos.
#[derive(Clone, Debug, PartialEq)]
enum Cartera {
    Completo,
    Resumen,
    Pendiente(String),
    Cerrada,
}

impl Cartera {
    fn con_detalle(&self) -> bool {
        matches!(self, Cartera::Completo)
    }
}

// ---------------------------------------------------------------- utilidades

fn iso(f: Fecha) -> String {
    format!("{:04}-{:02}-{:02}", f.anio, f.mes, f.dia)
}

fn sin_rayas(texto: &str) -> String {
    texto
        .chars()
        .map(|c| match c {
            RAYA_LARGA => ',',
            RAYA_MEDIA => '-',
            otro => otro,
        })
        .collect::<String>()
        .replace(",,", ",")
        .replace(" ,", ",")
}

/// Una sola línea segura para prosa y tablas: sin saltos, sin barras ni rayas largas.
fn linea(texto: &str) -> String {
    let plano = texto.split_whitespace().collect::<Vec<_>>().join(" ");
    sin_rayas(&plano).replace('|', "/")
}

fn comillas(texto: &str) -> String {
    format!(
        "\"{}\"",
        linea(texto).replace('\\', "\\\\").replace('"', "\\\"")
    )
}

fn norm(texto: &str) -> String {
    texto
        .chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'á' | 'à' | 'ä' => 'a',
            'é' | 'è' | 'ë' => 'e',
            'í' | 'ì' | 'ï' => 'i',
            'ó' | 'ò' | 'ö' => 'o',
            'ú' | 'ù' | 'ü' => 'u',
            otro => otro,
        })
        .collect()
}

fn primer_nombre(nombre: &str) -> &str {
    nombre.split_whitespace().next().unwrap_or(nombre)
}

fn peso(monto: u64) -> String {
    let digitos = monto.to_string();
    let mut grupos: Vec<&str> = Vec::new();
    let mut fin = digitos.len();
    while fin > 3 {
        grupos.push(&digitos[fin - 3..fin]);
        fin -= 3;
    }
    grupos.push(&digitos[..fin]);
    grupos.reverse();
    format!("${}", grupos.join("."))
}

fn area_texto(a: Area) -> &'static str {
    match a {
        Area::Direccion => "Dirección",
        Area::Ventas => "Ventas",
        Area::Finanzas => "Finanzas",
        Area::Operaciones => "Operaciones",
        Area::Marketing => "Marketing",
        Area::Legal => "Legal",
        Area::Personas => "Personas",
    }
}

fn nivel_texto(n: Nivel) -> &'static str {
    match n {
        Nivel::Completo => "completo",
        Nivel::SoloResumen => "solo resumen",
        Nivel::Nunca => "nunca",
    }
}

fn etapa_texto(e: Etapa) -> &'static str {
    match e {
        Etapa::Contacto => "Contacto",
        Etapa::Propuesta => "Propuesta",
        Etapa::Negociacion => "Negociación",
        Etapa::Ganado => "Ganado",
    }
}

fn fuente_nombre(f: Fuente) -> &'static str {
    FUENTES
        .iter()
        .find(|i| i.fuente == f)
        .map_or("Fuente", |i| i.nombre)
}

/// Tipos que acepta el schema del starter: slack, email, notion, gdoc, whatsapp, calendar,
/// claude-session, manual. Las reuniones transcritas y Zoom no tienen tipo propio: van como manual.
fn tipo_procedencia(f: Fuente) -> &'static str {
    match f {
        Fuente::Gmail => "email",
        Fuente::WhatsApp => "whatsapp",
        Fuente::Drive => "gdoc",
        Fuente::Calendar => "calendar",
        Fuente::Slack => "slack",
        Fuente::Reunion | Fuente::Zoom => "manual",
    }
}

fn confianza(fuentes: usize) -> &'static str {
    match fuentes {
        0 => "0.5",
        1 => "0.7",
        2 => "0.8",
        _ => "0.9",
    }
}

fn respuesta(respuestas: &[(u8, String)], numero: u8) -> Option<String> {
    respuestas
        .iter()
        .rev()
        .filter(|(n, _)| *n == numero)
        .map(|(_, t)| linea(t).trim_end_matches('.').trim().to_string())
        .find(|t| !t.is_empty())
}

/// Para insertar la respuesta dentro de una frase: baja la inicial salvo en siglas.
fn respuesta_en_frase(respuestas: &[(u8, String)], numero: u8) -> Option<String> {
    respuesta(respuestas, numero).map(|t| {
        let mut letras = t.chars();
        match (letras.next(), letras.next()) {
            (Some(a), Some(b)) if a.is_uppercase() && !b.is_uppercase() => {
                a.to_lowercase().chain(t.chars().skip(1)).collect()
            }
            _ => t,
        }
    })
}

fn empresa_de(c: &Corpus) -> String {
    let e = linea(&c.empresa);
    if e.is_empty() {
        EMPRESA_DEFECTO.to_string()
    } else {
        e
    }
}

fn archivo(ruta: &str, para_que: &str, contenido: String) -> ArchivoCerebro {
    ArchivoCerebro {
        ruta: sin_rayas(ruta),
        para_que: sin_rayas(para_que),
        contenido: sin_rayas(&contenido),
    }
}

// ---------------------------------------------------------------- procedencia

struct Procedencia {
    tipo: &'static str,
    id: String,
    cuando: String,
}

fn procedencia_yaml(items: &[Procedencia]) -> String {
    if items.is_empty() {
        return "provenance: []".to_string();
    }
    let mut filas = vec!["provenance:".to_string()];
    for p in items {
        filas.push(format!("  - source_type: {}", p.tipo));
        filas.push(format!("    source_id: {}", comillas(&p.id)));
        filas.push(format!("    captured_at: {}", comillas(&p.cuando)));
    }
    filas.join("\n")
}

fn procedencia_de(registros: &[&Registro]) -> Vec<Procedencia> {
    registros
        .iter()
        .take(MAX_PROCEDENCIA)
        .map(|r| Procedencia {
            tipo: tipo_procedencia(r.fuente),
            id: r.id.clone(),
            cuando: iso(r.fecha),
        })
        .collect()
}

fn campos_de_confianza(items: &[Procedencia], clase: &str, hoy: Fecha) -> String {
    [
        procedencia_yaml(items),
        format!("confidence: {}", confianza(items.len())),
        format!("freshness_days: {DIAS_FRESCURA}"),
        format!("last_verified: {}", comillas(&iso(hoy))),
        format!("source_count: {}", items.len()),
        format!("memory_class: {clase}"),
    ]
    .join("\n")
}

fn con_frontmatter(campos: &[String], cuerpo: &[String]) -> String {
    format!("---\n{}\n---\n\n{}\n", campos.join("\n"), cuerpo.join("\n"))
}

// ---------------------------------------------------------------- búsquedas en el corpus

fn buscar_persona<'a>(c: &'a Corpus, nombre: &str) -> Option<&'a Persona> {
    let buscado = norm(nombre);
    c.personas
        .iter()
        .find(|p| norm(primer_nombre(&p.nombre)) == buscado)
}

fn nombre_de_dueno(c: &Corpus, dueno_id: &str) -> String {
    let id = norm(dueno_id);
    c.personas
        .iter()
        .find(|p| norm(&p.id) == id || norm(primer_nombre(&p.nombre)) == id)
        .map(|p| primer_nombre(&p.nombre).to_string())
        .or_else(|| {
            INTERNOS
                .iter()
                .find(|i| norm(i.nombre) == id)
                .map(|i| i.nombre.to_string())
        })
        .unwrap_or_else(|| linea(dueno_id))
}

fn es_dueno(c: &Corpus, regla: &ReglaCompartir, nombre: &str) -> bool {
    norm(&nombre_de_dueno(c, &regla.dueno_id)) == norm(nombre)
}

fn cliente_clave(c: &Corpus, def: &ClaveDef) -> Cliente {
    let buscado = norm(def.contacto);
    c.clientes
        .iter()
        .find(|k| norm(&k.contacto) == buscado)
        .cloned()
        .unwrap_or_else(|| Cliente {
            id: String::new(),
            nombre: def.empresa.to_string(),
            segmento: String::new(),
            contacto: def.contacto.to_string(),
            contacto_rol: def.rol.to_string(),
            ciudad: String::new(),
            canal_preferido: def.canal,
            etapa: def.etapa,
            valor: def.valor,
            ultimo_contacto: def.ultimo,
            nuestro: false,
        })
}

fn por_fecha_desc(a: &&Registro, b: &&Registro) -> std::cmp::Ordering {
    b.fecha.cmp(&a.fecha).then_with(|| a.id.cmp(&b.id))
}

fn registros_visibles<'a>(
    c: &'a Corpus,
    cartera: &Cartera,
    filtro: impl Fn(&Registro) -> bool,
) -> Vec<&'a Registro> {
    let mut vistos: Vec<&Registro> = c
        .registros
        .iter()
        .filter(|r| filtro(r) && (cartera.con_detalle() || r.area != Area::Finanzas))
        .collect();
    vistos.sort_by(por_fecha_desc);
    vistos
}

// ---------------------------------------------------------------- permisos y cartera

fn es_cartera(r: &ReglaCompartir) -> bool {
    r.de == Area::Finanzas && r.a == Area::Ventas && norm(&r.dato).contains("cartera")
}

fn cartera_para_ventas(c: &Corpus, reglas: &[ReglaCompartir]) -> Cartera {
    let de_cartera: Vec<&ReglaCompartir> = reglas.iter().filter(|r| es_cartera(r)).collect();
    let aprobadas: Vec<&&ReglaCompartir> = de_cartera
        .iter()
        .filter(|r| r.estado == EstadoRegla::Aprobada)
        .collect();
    if !aprobadas.is_empty() {
        let nunca = aprobadas.iter().any(|r| r.nivel == Nivel::Nunca);
        let resumen = aprobadas.iter().any(|r| r.nivel == Nivel::SoloResumen);
        return match (nunca, resumen) {
            (true, _) => Cartera::Cerrada,
            (false, true) => Cartera::Resumen,
            (false, false) => Cartera::Completo,
        };
    }
    if let Some(r) = de_cartera
        .iter()
        .find(|r| r.estado == EstadoRegla::Propuesta)
    {
        return Cartera::Pendiente(nombre_de_dueno(c, &r.dueno_id));
    }
    if de_cartera.is_empty() {
        return Cartera::Pendiente("Martín".to_string());
    }
    Cartera::Cerrada
}

fn linea_regla(c: &Corpus, r: &ReglaCompartir) -> String {
    let ruta = format!(
        "{} a {}: {}",
        area_texto(r.de),
        area_texto(r.a),
        linea(&r.dato)
    );
    let dueno = nombre_de_dueno(c, &r.dueno_id);
    let revisa = if r.revisa.trim().is_empty() {
        HONGUITO_PERMISOS.to_string()
    } else {
        linea(&r.revisa)
    };
    match (r.estado, r.nivel) {
        (EstadoRegla::Aprobada, Nivel::Nunca) => {
            format!("- {ruta}: nunca se comparte. Dueño: {dueno}. Revisa: {revisa}.")
        }
        (EstadoRegla::Aprobada, nivel) => format!(
            "- {ruta}: {}. Dueño: {dueno}. Revisa: {revisa}.",
            nivel_texto(nivel)
        ),
        (EstadoRegla::Propuesta, nivel) => format!(
            "- {ruta} (propuesto: {}): pendiente del sí de {dueno}. No uses este dato hasta que lo apruebe.",
            nivel_texto(nivel)
        ),
        (EstadoRegla::Rechazada, _) => {
            format!("- {ruta}: {dueno} dijo que no. No se comparte.")
        }
    }
}

fn bloque_permisos(c: &Corpus, reglas: &[ReglaCompartir]) -> Vec<String> {
    let mut filas = vec![
        "## Permisos entre áreas".to_string(),
        String::new(),
        format!(
            "Celia propone, {HONGUITO_PERMISOS} revisa y deja registro, el dueño del dato dice sí desde su Bandeja. Si un permiso no está aprobado, no uses ese dato: di \"pendiente del sí de <dueño>\"."
        ),
    ];
    let grupos = [
        ("### Aprobadas", EstadoRegla::Aprobada),
        ("### Pendientes", EstadoRegla::Propuesta),
        (
            "### No compartidas por decisión del dueño",
            EstadoRegla::Rechazada,
        ),
    ];
    for (titulo, estado) in grupos {
        filas.push(String::new());
        filas.push(titulo.to_string());
        let delgrupo: Vec<String> = reglas
            .iter()
            .filter(|r| r.estado == estado)
            .map(|r| linea_regla(c, r))
            .collect();
        if delgrupo.is_empty() {
            filas.push("- Ninguna todavía.".to_string());
        }
        filas.extend(delgrupo);
    }
    filas
}

fn seccion_cartera(cartera: &Cartera, facturas: &[&Factura], hoy: Fecha) -> Vec<String> {
    let mut filas = vec!["## Cartera".to_string(), String::new()];
    match cartera {
        Cartera::Pendiente(dueno) => filas.push(format!(
            "Ventas todavía no ve la cartera de este cliente: pendiente del sí de {dueno}."
        )),
        Cartera::Cerrada => filas.push(
            "Finanzas no comparte la cartera con Ventas. Si hace falta, pídela en la Bandeja de Martín."
                .to_string(),
        ),
        Cartera::Resumen => {
            let vencido: u64 = facturas.iter().filter(|f| f.vence < hoy).map(|f| f.monto).sum();
            if vencido == 0 {
                filas.push("Sin saldo vencido (vista de solo resumen).".to_string());
            } else {
                filas.push(format!(
                    "Saldo vencido: {} (vista de solo resumen, sin detalle de facturas).",
                    peso(vencido)
                ));
            }
        }
        Cartera::Completo => {
            if facturas.is_empty() {
                filas.push("Sin facturas pendientes.".to_string());
            } else {
                let total: u64 = facturas.iter().map(|f| f.monto).sum();
                filas.push(format!(
                    "Debe {} en {} facturas pendientes.",
                    peso(total),
                    facturas.len()
                ));
            }
            for f in facturas {
                let estado = if f.vence < hoy {
                    format!("vencida hace {} días", f.vence.dias_hasta(hoy))
                } else {
                    format!("vence el {}", f.vence.texto_corto())
                };
                filas.push(format!("- {}: {}, {estado}.", f.id, peso(f.monto)));
            }
        }
    }
    filas
}

fn facturas_abiertas<'a>(c: &'a Corpus, cliente_id: &str) -> Vec<&'a Factura> {
    if cliente_id.is_empty() {
        return Vec::new();
    }
    let mut abiertas: Vec<&Factura> = c
        .facturas
        .iter()
        .filter(|f| f.cliente_id == cliente_id && !f.pagada)
        .collect();
    abiertas.sort_by(|a, b| a.vence.cmp(&b.vence).then_with(|| a.id.cmp(&b.id)));
    abiertas
}

// ---------------------------------------------------------------- CLAUDE.md

fn tabla_herramientas(fuentes: &[Fuente]) -> Vec<String> {
    let mut filas = vec![
        "| Herramienta | Para qué la uso |".to_string(),
        "|---|---|".to_string(),
    ];
    for i in FUENTES.iter().filter(|i| fuentes.contains(&i.fuente)) {
        filas.push(format!("| {} | {} |", i.nombre, i.uso));
    }
    filas
}

fn claude_md(
    c: &Corpus,
    respuestas: &[(u8, String)],
    fuentes: &[Fuente],
    reglas: &[ReglaCompartir],
    hoy: Fecha,
) -> ArchivoCerebro {
    let empresa = empresa_de(c);
    let nombre =
        buscar_persona(c, NOMBRE_SOFIA).map_or(NOMBRE_SOFIA.to_string(), |p| linea(&p.nombre));
    let decide = respuesta_en_frase(respuestas, PREGUNTA_DECIDE)
        .unwrap_or_else(|| DECIDE_DEFECTO.to_string());
    let tiempo = respuesta_en_frase(respuestas, PREGUNTA_TIEMPO)
        .unwrap_or_else(|| TIEMPO_DEFECTO.to_string());
    let privado = respuesta_en_frase(respuestas, PREGUNTA_PRIVADO)
        .unwrap_or_else(|| PRIVADO_DEFECTO.to_string());

    let campos = vec![
        "type: memory".to_string(),
        format!("created: {}", comillas(&iso(hoy))),
        format!("last_updated: {}", comillas(&iso(hoy))),
        format!("owner: {}", comillas(&nombre)),
        "para_que: \"Memoria de ventas que Claude carga al empezar cada sesión: quién es Sofía, qué decide, con quién trabaja y qué puede ver de otras áreas.\"".to_string(),
    ];
    let mut cuerpo = vec![
        "# Memory".to_string(),
        String::new(),
        "## Yo (Me)".to_string(),
        format!(
            "{nombre} es jefa de ventas de {empresa} (distribuidora de café de origen y harinas, 28 personas). Responsable de \"Crecer ventas 15 %\". Laura, la fundadora, la invitó a montar el cerebro de ventas."
        ),
        format!("Lo que decido más seguido: {decide}."),
        String::new(),
        "## Foco actual (Current Focus)".to_string(),
        "- Crecer ventas 15 %: noviembre va en $412M de una meta de $450M.".to_string(),
        "- Abrir 3 hoteles nuevos: Hotel Casa Verde (negociación, decide antes del 4 de diciembre) y Hostal La Ceiba (propuesta sin respuesta).".to_string(),
        format!("- Recuperar tiempo en: {tiempo}."),
        String::new(),
        "## Gente (People)".to_string(),
    ];
    for def in &INTERNOS {
        let rol = buscar_persona(c, def.nombre).map_or(def.rol.to_string(), |p| linea(&p.rol));
        cuerpo.push(format!("- [[{}]]: {rol}. {}", def.nombre, def.lleva));
    }
    for def in &CLIENTES_CLAVE {
        let k = cliente_clave(c, def);
        cuerpo.push(format!(
            "- [[{}]]: {} de {}, cliente clave.",
            linea(&k.contacto),
            linea(&k.contacto_rol),
            linea(&k.nombre)
        ));
    }
    cuerpo.extend([
        String::new(),
        "## Herramientas que uso (Tools I Use)".to_string(),
    ]);
    cuerpo.extend(tabla_herramientas(fuentes));
    if let Some(extra) = respuesta(respuestas, PREGUNTA_FUENTES) {
        cuerpo.push(String::new());
        cuerpo.push(format!("Además, en mis palabras: {extra}."));
    }
    if !fuentes.contains(&Fuente::Zoom) {
        cuerpo.push(String::new());
        cuerpo.push(
            "Zoom está pendiente de conectar. Cuando se conecte, Celia escuchará mis reuniones y dejará el acta."
                .to_string(),
        );
    }
    cuerpo.extend([
        String::new(),
        "## Términos clave (Key Terms)".to_string(),
        "- Honguitos: agentes con puesto propio. Celia (jefa de gabinete), Truffle (ventas), Reishi (finanzas), Bolete (operaciones), Morel (investigación), Amanita (seguridad y permisos).".to_string(),
        "- La colonia: todos los honguitos de Andina trabajando juntos.".to_string(),
        "- Bandeja: lo que \"espera tu sí\". Nada sale sin mi sí.".to_string(),
        String::new(),
        "## Mapa del cerebro (Vault Map)".to_string(),
        "- Home/: perfil profesional (About Me).".to_string(),
        "- CRM/: una ficha por persona, interna o cliente clave.".to_string(),
        "- Mapa/: Dónde vive cada cosa.".to_string(),
        "- Decisiones/: una nota por decisión, con su fuente y su resultado.".to_string(),
        String::new(),
    ]);
    cuerpo.extend(bloque_permisos(c, reglas));
    cuerpo.extend([
        String::new(),
        "## Reglas (Rules)".to_string(),
        "1. Cita o no afirmes: cada dato lleva su fuente (\"De dónde salió\"). Si no está en el cerebro, dilo y no inventes.".to_string(),
        "2. Mycelium hoy solo deja borradores: yo envío. Nada sale sin mi sí.".to_string(),
        "3. Usa solo lo que los permisos entre áreas aprueban. Lo pendiente se nombra como pendiente.".to_string(),
        "4. Español neutro, frases cortas.".to_string(),
        format!("5. Lo que no debe ver nadie fuera de ventas: {privado}."),
        String::new(),
        "## Protección de contenido personal, NO NEGOCIABLE".to_string(),
        "Este cerebro es solo de negocio. Nunca guardes aquí diarios, chats de IA, reflexiones personales ni contexto personal de las fichas CRM. Si algo toca lo personal y lo laboral, va al cerebro personal, no a este. Ante la duda, déjalo fuera.".to_string(),
    ]);
    archivo(
        RUTA_CLAUDE,
        "Memoria de ventas que Claude carga al empezar cada sesión: quién es Sofía, qué decide, con quién trabaja y qué puede ver de otras áreas.",
        con_frontmatter(&campos, &cuerpo),
    )
}

// ---------------------------------------------------------------- About Me

fn about_me(c: &Corpus, respuestas: &[(u8, String)], hoy: Fecha) -> ArchivoCerebro {
    let empresa = empresa_de(c);
    let nombre =
        buscar_persona(c, NOMBRE_SOFIA).map_or(NOMBRE_SOFIA.to_string(), |p| linea(&p.nombre));
    let decide = respuesta_en_frase(respuestas, PREGUNTA_DECIDE)
        .unwrap_or_else(|| DECIDE_DEFECTO.to_string());
    let gente = respuesta(respuestas, PREGUNTA_GENTE)
        .unwrap_or_else(|| "Martín, Diego y Laura".to_string());
    let tiempo = respuesta_en_frase(respuestas, PREGUNTA_TIEMPO)
        .unwrap_or_else(|| TIEMPO_DEFECTO.to_string());
    let privado = respuesta_en_frase(respuestas, PREGUNTA_PRIVADO)
        .unwrap_or_else(|| PRIVADO_DEFECTO.to_string());
    let campos = vec![
        "type: profile".to_string(),
        format!("created: {}", comillas(&iso(hoy))),
        format!("last_updated: {}", comillas(&iso(hoy))),
        "para_que: \"Perfil profesional de Sofía: lo que Claude consulta cuando necesita más contexto que CLAUDE.md.\"".to_string(),
    ];
    let cuerpo = vec![
        "## About Me".to_string(),
        String::new(),
        "*Perfil profesional. Lo personal no entra en el cerebro de equipo.*".to_string(),
        String::new(),
        "## Identidad (Identity)".to_string(),
        format!("- **Nombre:** {nombre}"),
        "- **Idioma:** español".to_string(),
        String::new(),
        "## Trabajo (Work)".to_string(),
        format!("- **Qué hago:** jefa de ventas de {empresa}."),
        "- **Objetivo del año:** Crecer ventas 15 %.".to_string(),
        format!("- **Lo que decido más seguido:** {decide}."),
        format!("- **Lo que más tiempo me quita:** {tiempo}."),
        String::new(),
        "## Relaciones (Relationships)".to_string(),
        format!("- **Con quién trabajo:** {gente}."),
        "- **Quién me invitó:** Laura, la fundadora, que ya conectó las fuentes de Andina."
            .to_string(),
        "- **Fichas:** [[Laura]], [[Martín]], [[Diego]].".to_string(),
        String::new(),
        "## Límites (Boundaries)".to_string(),
        format!("- **No debe ver nadie fuera de ventas:** {privado}."),
        String::new(),
        "## Notas (Notes)".to_string(),
        format!(
            "- {}: onboarding con Celia. Primer día del cerebro de ventas.",
            iso(hoy)
        ),
    ];
    archivo(
        RUTA_ABOUT,
        "Perfil profesional de Sofía: lo que Claude consulta cuando necesita más contexto que CLAUDE.md.",
        con_frontmatter(&campos, &cuerpo),
    )
}

// ---------------------------------------------------------------- CRM

fn lista_senales(registros: &[&Registro]) -> Vec<String> {
    if registros.is_empty() {
        return vec!["- Todavía sin señales registradas.".to_string()];
    }
    registros
        .iter()
        .take(MAX_SENALES)
        .map(|r| {
            format!(
                "- {}: {}. Fuente: {}.",
                r.fecha.texto_corto(),
                linea(&r.titulo),
                linea(&r.ubicacion)
            )
        })
        .collect()
}

fn ficha_interna(
    c: &Corpus,
    def: &InternoDef,
    respuestas: &[(u8, String)],
    cartera: &Cartera,
    reglas: &[ReglaCompartir],
    hoy: Fecha,
) -> ArchivoCerebro {
    let persona = buscar_persona(c, def.nombre);
    let rol = persona.map_or(def.rol.to_string(), |p| linea(&p.rol));
    let area = persona.map_or(def.area, |p| p.area);
    let id = persona.map(|p| p.id.clone());
    let registros = registros_visibles(c, cartera, |r| {
        id.as_deref().is_some_and(|i| r.autor_id == i)
    });
    let prov = procedencia_de(&registros);
    let mencionado =
        respuesta(respuestas, PREGUNTA_GENTE).is_some_and(|t| norm(&t).contains(&norm(def.nombre)));
    let relacion = if mencionado {
        "Sofía lo mencionó en la entrevista."
    } else {
        "Detectado en el espacio de Andina."
    };
    let mut campos = vec![
        "type: person".to_string(),
        format!("created: {}", comillas(&iso(hoy))),
        "relationship: colleague".to_string(),
        format!("company: {}", comillas(&empresa_de(c))),
        "status: active".to_string(),
        format!("area: {}", comillas(area_texto(area))),
        format!("honguito: {}", comillas(def.honguito)),
        "person_relationship_type: \"colleague\"".to_string(),
        "person_is_public_figure: false".to_string(),
    ];
    if let Some(ultima) = registros.first() {
        campos.push(format!(
            "last_interaction: {}",
            comillas(&iso(ultima.fecha))
        ));
    }
    campos.push(format!(
        "para_que: {}",
        comillas(&format!(
            "Ficha profesional de {} para saber qué lleva y qué decide dentro de ventas.",
            def.nombre
        ))
    ));
    campos.push(campos_de_confianza(&prov, "procedural", hoy));

    let propias: Vec<String> = reglas
        .iter()
        .filter(|r| es_dueno(c, r, def.nombre))
        .map(|r| linea_regla(c, r))
        .collect();
    let mut cuerpo = vec![
        format!("# {}", def.nombre),
        String::new(),
        format!("*{rol}.*"),
        String::new(),
        format!("**Área:** {}", area_texto(area)),
        format!("**Relación con Sofía:** {relacion}"),
        format!("**Honguito:** {}", def.honguito),
        format!("**Qué lleva:** {}", def.lleva),
        String::new(),
        "## Permisos que decide".to_string(),
    ];
    if propias.is_empty() {
        cuerpo.push("- Ninguno por ahora.".to_string());
    }
    cuerpo.extend(propias);
    cuerpo.extend([String::new(), "## Últimas señales".to_string()]);
    cuerpo.extend(lista_senales(&registros));
    archivo(
        &format!("CRM/{}.md", def.nombre),
        &format!(
            "Ficha profesional de {} para saber qué lleva y qué decide dentro de ventas.",
            def.nombre
        ),
        con_frontmatter(&campos, &cuerpo),
    )
}

fn ficha_cliente(c: &Corpus, def: &ClaveDef, cartera: &Cartera, hoy: Fecha) -> ArchivoCerebro {
    let k = cliente_clave(c, def);
    let registros = registros_visibles(c, cartera, |r| {
        !k.id.is_empty() && r.cliente_id.as_deref() == Some(k.id.as_str())
    });
    let prov = procedencia_de(&registros);
    let para_que = format!(
        "Ficha de {} ({}) para saber qué se le ofreció, en qué etapa está y qué sigue.",
        linea(&k.contacto),
        linea(&k.nombre)
    );
    let mut campos = vec![
        "type: person".to_string(),
        format!("created: {}", comillas(&iso(hoy))),
        "relationship: client".to_string(),
        format!("company: {}", comillas(&k.nombre)),
        "status: active".to_string(),
        format!("role: {}", comillas(&k.contacto_rol)),
        format!("stage: {}", comillas(etapa_texto(k.etapa))),
        format!("last_interaction: {}", comillas(&iso(k.ultimo_contacto))),
        format!("next_step: {}", comillas(def.siguiente)),
        format!("priority: {}", def.prioridad),
        "person_relationship_type: \"client\"".to_string(),
        "person_is_public_figure: false".to_string(),
        format!("para_que: {}", comillas(&para_que)),
    ];
    campos.push(campos_de_confianza(&prov, "procedural", hoy));

    let mut cuerpo = vec![
        format!("# {}", linea(&k.contacto)),
        String::new(),
        format!("*{} de {}.*", linea(&k.contacto_rol), linea(&k.nombre)),
        String::new(),
        format!("**Etapa:** {}", etapa_texto(k.etapa)),
    ];
    if k.valor > 0 {
        cuerpo.push(format!("**Oportunidad:** {} al año", peso(k.valor)));
    }
    cuerpo.push(format!("**Canal:** {}", fuente_nombre(k.canal_preferido)));
    cuerpo.push(format!(
        "**Último contacto:** {}",
        k.ultimo_contacto.texto_corto()
    ));
    cuerpo.extend([
        String::new(),
        "## Qué sigue".to_string(),
        linea(def.siguiente),
        String::new(),
        "## Últimas señales".to_string(),
    ]);
    cuerpo.extend(lista_senales(&registros));
    cuerpo.push(String::new());
    cuerpo.extend(seccion_cartera(cartera, &facturas_abiertas(c, &k.id), hoy));
    archivo(
        &format!("CRM/{}.md", linea(&k.contacto)),
        &para_que,
        con_frontmatter(&campos, &cuerpo),
    )
}

// ---------------------------------------------------------------- Mapa

fn mapa_donde_vive(c: &Corpus, fuentes: &[Fuente], hoy: Fecha) -> ArchivoCerebro {
    let conectadas: Vec<&InfoFuente> = FUENTES
        .iter()
        .filter(|i| fuentes.contains(&i.fuente))
        .collect();
    let pendientes: Vec<&InfoFuente> = FUENTES
        .iter()
        .filter(|i| !fuentes.contains(&i.fuente))
        .collect();
    let campos = vec![
        "type: map".to_string(),
        format!("last_updated: {}", comillas(&iso(hoy))),
        "para_que: \"Dice dónde vive cada dato de ventas, quién lo cuida y qué honguito lo lee.\""
            .to_string(),
    ];
    let mut cuerpo = vec![
        "# Dónde vive cada cosa".to_string(),
        String::new(),
        "## Fuentes conectadas".to_string(),
        String::new(),
        "| Fuente | Ubicación | Dueño | Honguito |".to_string(),
        "|---|---|---|---|".to_string(),
    ];
    for i in &conectadas {
        cuerpo.push(format!(
            "| {} | {} | {} | {} |",
            i.nombre, i.ubicacion, i.dueno, i.honguito
        ));
    }
    if !pendientes.is_empty() {
        cuerpo.extend([String::new(), "## Sin conectar".to_string(), String::new()]);
        for i in &pendientes {
            cuerpo.push(format!("- {}: pendiente de conectar. {}.", i.nombre, i.uso));
        }
    }
    cuerpo.extend([String::new(), "## Documentos".to_string(), String::new()]);
    if c.documentos.is_empty() {
        cuerpo.push("Sin documentos cargados todavía.".to_string());
    } else {
        cuerpo.push("| Documento | Ubicación | Estado | Honguito |".to_string());
        cuerpo.push("|---|---|---|---|".to_string());
        for d in &c.documentos {
            cuerpo.push(format!(
                "| {} | {} | {} | {} |",
                linea(&d.nombre),
                linea(&d.ruta),
                linea(&d.estado),
                linea(&d.honguito)
            ));
        }
    }
    cuerpo.extend([String::new(), "## Decisiones".to_string(), String::new()]);
    if c.decisiones.is_empty() {
        cuerpo.push("Sin decisiones registradas todavía.".to_string());
    }
    for d in &c.decisiones {
        let minuto = d.minuto.map_or(String::new(), |m| format!(" (minuto {m})"));
        cuerpo.push(format!(
            "- {}: {}, {}{minuto}.",
            d.fecha.texto_corto(),
            linea(&d.titulo),
            linea(&d.origen)
        ));
    }
    archivo(
        RUTA_MAPA,
        "Dice dónde vive cada dato de ventas, quién lo cuida y qué honguito lo lee.",
        con_frontmatter(&campos, &cuerpo),
    )
}

// ---------------------------------------------------------------- Decisión

fn decision_descuento(c: &Corpus, cartera: &Cartera, hoy: Fecha) -> ArchivoCerebro {
    let def = &CLIENTES_CLAVE[1];
    let k = cliente_clave(c, def);
    let registros = registros_visibles(c, cartera, |r| {
        !k.id.is_empty() && r.cliente_id.as_deref() == Some(k.id.as_str())
    });
    let mut prov = procedencia_de(&registros);
    if let Some(d) = c
        .decisiones
        .iter()
        .find(|d| norm(&d.titulo).contains("precio"))
    {
        prov.push(Procedencia {
            tipo: "manual",
            id: d.id.clone(),
            cuando: iso(d.fecha),
        });
    }
    let facturas = facturas_abiertas(c, &k.id);
    let titulo = format!(
        "Descuento de {DESCUENTO_PEDIDO_PCT} % a {}",
        linea(&k.nombre)
    );
    let ruta = format!("Decisiones/{} Descuento Café Altura.md", iso(hoy));
    let para_que = "Deja escrita la decisión del descuento a Café Altura, con sus fuentes, para llenar el resultado cuando se resuelva.";
    let campos = vec![
        "type: decision".to_string(),
        format!("decision_date: {}", comillas(&iso(hoy))),
        format!("creationDate: {}", comillas(&iso(hoy))),
        "stakes: medium".to_string(),
        "speed: deliberate".to_string(),
        "outcome: \"\"".to_string(),
        "pattern: \"\"".to_string(),
        format!("para_que: {}", comillas(para_que)),
        campos_de_confianza(&prov, "episodic", hoy),
        "entity_ids: {}".to_string(),
    ];
    let mut cuerpo = vec![
        format!("# {titulo}"),
        String::new(),
        "## Pregunta".to_string(),
        format!(
            "{} ({}, cliente desde 2024) pidió {DESCUENTO_PEDIDO_PCT} % de descuento en el próximo pedido. ¿Se lo doy?",
            linea(&k.contacto),
            linea(&k.nombre)
        ),
        String::new(),
        "## Lo que dice el cerebro".to_string(),
        String::new(),
    ];
    cuerpo.extend(lista_senales(&registros));
    if let Some(d) = c
        .decisiones
        .iter()
        .find(|d| norm(&d.titulo).contains("precio"))
    {
        cuerpo.push(format!(
            "- Decisión del comité del {}: {}.",
            d.fecha.texto_corto(),
            linea(&d.titulo)
        ));
    }
    cuerpo.push(String::new());
    cuerpo.extend(seccion_cartera(cartera, &facturas, hoy));
    cuerpo.extend([String::new(), "## Recomendación de Truffle".to_string()]);
    let vencidas = facturas.iter().any(|f| f.vence < hoy);
    match cartera {
        Cartera::Completo if vencidas => {
            let primera = facturas.iter().find(|f| f.vence < hoy).map_or("la factura vencida", |f| f.id.as_str());
            cuerpo.push(format!(
                "No dar {DESCUENTO_PEDIDO_PCT} % antes de cobrar. Ofrecer {DESCUENTO_OFERTA_PCT} % en el próximo pedido si paga {primera} esta semana."
            ));
        }
        Cartera::Completo => cuerpo.push(format!(
            "Sin facturas vencidas. Se puede evaluar {DESCUENTO_PEDIDO_PCT} % con el precio de lista y la decisión del comité."
        )),
        Cartera::Resumen => cuerpo.push(
            "Hay saldo según el resumen, sin detalle de facturas. Pedir el detalle a Martín antes de decidir."
                .to_string(),
        ),
        Cartera::Pendiente(dueno) => cuerpo.push(format!(
            "Sin la cartera no hay base para recomendar: pendiente del sí de {dueno}."
        )),
        Cartera::Cerrada => cuerpo.push(
            "Finanzas no comparte la cartera con Ventas, así que esta decisión se toma sin ese dato."
                .to_string(),
        ),
    }
    cuerpo.extend([
        String::new(),
        "## Decide".to_string(),
        format!(
            "Sofía, con el sí de [[Martín]] (finanzas) si hay saldo. Hablar con [[{}]].",
            linea(&k.contacto)
        ),
        String::new(),
        "## Resultado".to_string(),
        "Pendiente. Se llena cuando la decisión se resuelva.".to_string(),
    ]);
    archivo(&ruta, para_que, con_frontmatter(&campos, &cuerpo))
}

// ---------------------------------------------------------------- API pública

/// respuestas: (número de pregunta 1 a 5, texto) de la entrevista.
///
/// Devuelve 9 archivos en este orden: CLAUDE.md, Home/About Me.md, CRM de Martín, Diego y Laura,
/// CRM de Paula Ríos y Martín Rey, Mapa/Dónde vive cada cosa.md y la decisión del descuento.
/// Si falta una respuesta usa lo de CONCEPTO. Si falta algo en el corpus usa los datos de CONCEPTO
/// para esa ficha. La cartera de Finanzas solo aparece si una regla Finanzas a Ventas con "cartera"
/// está aprobada y no es "nunca".
pub fn archivos_onboarding(
    c: &Corpus,
    respuestas: &[(u8, String)],
    fuentes: &[Fuente],
    reglas: &[ReglaCompartir],
    hoy: Fecha,
) -> Vec<ArchivoCerebro> {
    let cartera = cartera_para_ventas(c, reglas);
    let mut todos = vec![
        claude_md(c, respuestas, fuentes, reglas, hoy),
        about_me(c, respuestas, hoy),
    ];
    todos.extend(
        INTERNOS
            .iter()
            .map(|def| ficha_interna(c, def, respuestas, &cartera, reglas, hoy)),
    );
    todos.extend(
        CLIENTES_CLAVE
            .iter()
            .map(|def| ficha_cliente(c, def, &cartera, hoy)),
    );
    todos.push(mapa_donde_vive(c, fuentes, hoy));
    todos.push(decision_descuento(c, &cartera, hoy));
    todos
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fecha::HOY;
    use crate::model::{
        Area, Cliente, Decision, Documento, EstadoRegla, Etapa, Factura, Nivel, Persona, Registro,
        Tono,
    };

    const RAYA: char = '\u{2014}';
    const SEMILLA_RAYA: &str = "Precios\u{2014}y descuentos";

    fn persona(id: &str, nombre: &str, rol: &str, area: Area) -> Persona {
        Persona {
            id: id.to_string(),
            nombre: nombre.to_string(),
            rol: rol.to_string(),
            area,
        }
    }

    fn cliente(
        id: &str,
        nombre: &str,
        contacto: &str,
        rol: &str,
        etapa: Etapa,
        valor: u64,
    ) -> Cliente {
        Cliente {
            id: id.to_string(),
            nombre: nombre.to_string(),
            segmento: "Hoteles".to_string(),
            contacto: contacto.to_string(),
            contacto_rol: rol.to_string(),
            ciudad: "Medellín".to_string(),
            canal_preferido: Fuente::Gmail,
            etapa,
            valor,
            ultimo_contacto: Fecha::new(2026, 11, 20),
            nuestro: false,
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn registro(
        id: &str,
        fuente: Fuente,
        area: Area,
        fecha: Fecha,
        autor: &str,
        cliente_id: Option<&str>,
        titulo: &str,
        ubicacion: &str,
    ) -> Registro {
        Registro {
            id: id.to_string(),
            fuente,
            area,
            fecha,
            autor_id: autor.to_string(),
            cliente_id: cliente_id.map(str::to_string),
            titulo: titulo.to_string(),
            cuerpo: "cuerpo de prueba".to_string(),
            ubicacion: ubicacion.to_string(),
            etiquetas: Vec::new(),
        }
    }

    fn factura(id: &str, cliente_id: &str, monto: u64, vence: Fecha) -> Factura {
        Factura {
            id: id.to_string(),
            cliente_id: cliente_id.to_string(),
            monto,
            emitida: Fecha::new(2026, 10, 1),
            vence,
            pagada: false,
        }
    }

    fn corpus_de_prueba() -> Corpus {
        Corpus {
            empresa: "Andina Alimentos".to_string(),
            personas: vec![
                persona("p_sofia", "Sofía", "Jefa de ventas", Area::Ventas),
                persona("p_laura", "Laura", "Fundadora", Area::Direccion),
                persona("p_martin", "Martín", "Finanzas", Area::Finanzas),
                persona("p_diego", "Diego", "Operaciones", Area::Operaciones),
            ],
            clientes: vec![
                cliente(
                    "c_casa",
                    "Hotel Casa Verde",
                    "Paula Ríos",
                    "Compras",
                    Etapa::Negociacion,
                    24_000_000,
                ),
                cliente(
                    "c_altura",
                    "Café Altura",
                    "Martín Rey",
                    "Gerente",
                    Etapa::Ganado,
                    0,
                ),
            ],
            registros: vec![
                registro(
                    "r1",
                    Fuente::Reunion,
                    Area::Ventas,
                    Fecha::new(2026, 11, 23),
                    "p_sofia",
                    Some("c_casa"),
                    "Llamada con Paula",
                    "Llamada con Paula, 23 de noviembre (minuto 14)",
                ),
                registro(
                    "r2",
                    Fuente::Gmail,
                    Area::Ventas,
                    Fecha::new(2026, 11, 18),
                    "p_sofia",
                    Some("c_casa"),
                    "Correo de Paula",
                    "Correo de Paula Ríos, 18 de noviembre",
                ),
                registro(
                    "r3",
                    Fuente::WhatsApp,
                    Area::Ventas,
                    Fecha::new(2026, 11, 20),
                    "p_sofia",
                    Some("c_altura"),
                    "Pide 8 % de descuento",
                    "WhatsApp de Martín Rey, 20 de noviembre",
                ),
                registro(
                    "r4",
                    Fuente::Gmail,
                    Area::Ventas,
                    Fecha::new(2026, 11, 12),
                    "p_sofia",
                    Some("c_altura"),
                    "Pagan la próxima semana",
                    "Correo de Martín Rey, 12 de noviembre",
                ),
                registro(
                    "r5",
                    Fuente::Drive,
                    Area::Finanzas,
                    Fecha::new(2026, 11, 23),
                    "p_martin",
                    Some("c_altura"),
                    "Hoja de cartera FAC-1019",
                    "Drive > Finanzas > Hoja de cartera",
                ),
                registro(
                    "r6",
                    Fuente::Slack,
                    Area::Operaciones,
                    Fecha::new(2026, 11, 19),
                    "p_diego",
                    None,
                    "Ruta del norte",
                    "Slack #bodega",
                ),
            ],
            facturas: vec![
                factura("FAC-1019", "c_altura", 7_900_000, Fecha::new(2026, 11, 10)),
                factura("FAC-1032", "c_altura", 10_500_000, Fecha::new(2026, 11, 28)),
            ],
            pedidos: Vec::new(),
            decisiones: vec![Decision {
                id: "d1".to_string(),
                titulo: "Subir 6 % el precio del café desde enero".to_string(),
                fecha: Fecha::new(2026, 11, 16),
                origen: "Comité semanal".to_string(),
                minuto: Some(18),
                area: Area::Direccion,
            }],
            documentos: vec![Documento {
                id: "doc1".to_string(),
                nombre: "Lista de precios 2026".to_string(),
                ruta: "Drive > Ventas".to_string(),
                estado: "Al día".to_string(),
                tono: Tono::Bien,
                actualizado: Some(Fecha::new(2026, 11, 2)),
                honguito: "Truffle".to_string(),
            }],
        }
    }

    fn corpus_vacio() -> Corpus {
        Corpus {
            empresa: "Andina Alimentos".to_string(),
            personas: Vec::new(),
            clientes: Vec::new(),
            registros: Vec::new(),
            facturas: Vec::new(),
            pedidos: Vec::new(),
            decisiones: Vec::new(),
            documentos: Vec::new(),
        }
    }

    fn regla(
        id: &str,
        de: Area,
        a: Area,
        dato: &str,
        nivel: Nivel,
        dueno: &str,
        estado: EstadoRegla,
    ) -> ReglaCompartir {
        ReglaCompartir {
            id: id.to_string(),
            de,
            a,
            dato: dato.to_string(),
            nivel,
            dueno_id: dueno.to_string(),
            estado,
            por_que: "prueba".to_string(),
            revisa: "Amanita".to_string(),
        }
    }

    fn reglas_mixtas() -> Vec<ReglaCompartir> {
        vec![
            regla(
                "r_cartera",
                Area::Finanzas,
                Area::Ventas,
                "Cartera por cliente",
                Nivel::Completo,
                "p_martin",
                EstadoRegla::Aprobada,
            ),
            regla(
                "r_nomina",
                Area::Finanzas,
                Area::Ventas,
                "Nómina",
                Nivel::Nunca,
                "p_martin",
                EstadoRegla::Aprobada,
            ),
            regla(
                "r_margenes",
                Area::Finanzas,
                Area::Ventas,
                "Márgenes por producto",
                Nivel::SoloResumen,
                "p_martin",
                EstadoRegla::Propuesta,
            ),
            regla(
                "r_segmentos",
                Area::Ventas,
                Area::Marketing,
                "Clientes y segmentos",
                Nivel::SoloResumen,
                "p_sofia",
                EstadoRegla::Rechazada,
            ),
        ]
    }

    fn reglas_sin_cartera_aprobada() -> Vec<ReglaCompartir> {
        vec![regla(
            "r_cartera",
            Area::Finanzas,
            Area::Ventas,
            "Cartera por cliente",
            Nivel::Completo,
            "p_martin",
            EstadoRegla::Propuesta,
        )]
    }

    fn fuentes_conectadas() -> Vec<Fuente> {
        vec![
            Fuente::Gmail,
            Fuente::WhatsApp,
            Fuente::Drive,
            Fuente::Calendar,
            Fuente::Slack,
            Fuente::Reunion,
        ]
    }

    fn respuestas_completas() -> Vec<(u8, String)> {
        vec![
            (1, "Precios y descuentos, seguimiento".to_string()),
            (2, "Martín, Diego y Laura".to_string()),
            (3, "Gmail ventas@, WhatsApp de clientes".to_string()),
            (4, "Perseguir respuestas".to_string()),
            (5, "La nómina".to_string()),
        ]
    }

    fn generar(c: &Corpus, r: &[(u8, String)], reglas: &[ReglaCompartir]) -> Vec<ArchivoCerebro> {
        archivos_onboarding(c, r, &fuentes_conectadas(), reglas, HOY)
    }

    fn archivo<'a>(todos: &'a [ArchivoCerebro], ruta: &str) -> &'a ArchivoCerebro {
        todos
            .iter()
            .find(|a| a.ruta == ruta)
            .unwrap_or_else(|| panic!("falta el archivo {ruta}"))
    }

    fn frontmatter(contenido: &str) -> &str {
        let resto = contenido.strip_prefix("---\n").expect("no empieza con ---");
        let fin = resto.find("\n---\n").expect("frontmatter sin cierre");
        &resto[..fin]
    }

    fn seccion<'a>(contenido: &'a str, titulo: &str) -> &'a str {
        let inicio = contenido
            .find(titulo)
            .unwrap_or_else(|| panic!("falta {titulo}"));
        let resto = &contenido[inicio + titulo.len()..];
        let fin = resto.find("\n#").unwrap_or(resto.len());
        &resto[..fin]
    }

    const RUTAS_ESPERADAS: [&str; 9] = [
        "CLAUDE.md",
        "Home/About Me.md",
        "CRM/Martín.md",
        "CRM/Diego.md",
        "CRM/Laura.md",
        "CRM/Paula Ríos.md",
        "CRM/Martín Rey.md",
        "Mapa/Dónde vive cada cosa.md",
        "Decisiones/2026-11-23 Descuento Café Altura.md",
    ];

    #[test]
    fn son_nueve_archivos_con_las_rutas_del_contrato() {
        for c in [corpus_de_prueba(), corpus_vacio()] {
            let todos = generar(&c, &respuestas_completas(), &reglas_mixtas());
            let mut rutas: Vec<&str> = todos.iter().map(|a| a.ruta.as_str()).collect();
            rutas.sort_unstable();
            let mut esperadas = RUTAS_ESPERADAS.to_vec();
            esperadas.sort_unstable();
            assert_eq!(rutas, esperadas);
        }
    }

    #[test]
    fn el_primer_archivo_es_claude_md_y_el_segundo_about_me() {
        let todos = generar(
            &corpus_de_prueba(),
            &respuestas_completas(),
            &reglas_mixtas(),
        );
        assert_eq!(todos[0].ruta, "CLAUDE.md");
        assert_eq!(todos[1].ruta, "Home/About Me.md");
    }

    #[test]
    fn todo_archivo_empieza_con_frontmatter_cerrado_y_tiene_para_que() {
        let todos = generar(
            &corpus_de_prueba(),
            &respuestas_completas(),
            &reglas_mixtas(),
        );
        for a in &todos {
            assert!(a.contenido.starts_with("---\n"), "{} sin ---", a.ruta);
            let fm = frontmatter(&a.contenido);
            assert!(
                fm.contains("para_que: "),
                "{} sin para_que en frontmatter",
                a.ruta
            );
            assert!(!a.para_que.trim().is_empty(), "{} sin para_que", a.ruta);
            let lineas_guion = a.contenido.lines().filter(|l| *l == "---").count();
            assert_eq!(lineas_guion, 2, "{} tiene lineas --- de mas", a.ruta);
        }
    }

    #[test]
    fn ningun_archivo_lleva_rayas_largas_ni_con_respuestas_que_las_traen() {
        let mut r = respuestas_completas();
        r[0] = (1, SEMILLA_RAYA.to_string());
        r.push((4, format!("Buscar{RAYA}precios")));
        let todos = generar(&corpus_de_prueba(), &r, &reglas_mixtas());
        for a in &todos {
            assert!(!a.contenido.contains(RAYA), "raya larga en {}", a.ruta);
            assert!(
                !a.para_que.contains(RAYA),
                "raya larga en para_que de {}",
                a.ruta
            );
            assert!(!a.ruta.contains(RAYA));
        }
        assert!(archivo(&todos, "CLAUDE.md").contenido.contains("Precios"));
    }

    #[test]
    fn claude_md_dice_quien_es_sofia_y_usa_sus_respuestas() {
        let todos = generar(
            &corpus_de_prueba(),
            &respuestas_completas(),
            &reglas_mixtas(),
        );
        let md = &archivo(&todos, "CLAUDE.md").contenido;
        assert!(md.contains("# Memory"));
        assert!(md.contains("## Yo (Me)"));
        assert!(md.contains("Sofía"));
        assert!(md.contains("jefa de ventas"));
        assert!(md.contains("precios y descuentos, seguimiento"));
        assert!(md.contains("perseguir respuestas"));
        assert!(md.contains("## Herramientas que uso (Tools I Use)"));
        assert!(md.contains("## Gente (People)"));
        assert!(md.contains("[[Laura]]") && md.contains("[[Martín]]") && md.contains("[[Diego]]"));
        assert!(md.contains("Protección de contenido personal"));
    }

    #[test]
    fn sin_respuestas_usa_lo_de_concepto() {
        let todos = generar(&corpus_de_prueba(), &[], &reglas_mixtas());
        let md = &archivo(&todos, "CLAUDE.md").contenido;
        assert!(md.contains("precios y descuentos"));
        assert!(md.contains("perseguir respuestas"));
        assert!(md.contains("nómina"));
    }

    #[test]
    fn respuestas_duplicadas_gana_la_ultima_y_las_vacias_se_ignoran() {
        let r = vec![
            (1, "Primera".to_string()),
            (1, "Visitas y metas".to_string()),
            (4, "   ".to_string()),
        ];
        let todos = generar(&corpus_de_prueba(), &r, &reglas_mixtas());
        let md = &archivo(&todos, "CLAUDE.md").contenido;
        assert!(md.contains("visitas y metas"));
        assert!(!md.contains("Primera"));
        assert!(md.contains("perseguir respuestas"));
    }

    #[test]
    fn texto_libre_con_guiones_y_barras_no_rompe_el_formato() {
        let r = vec![(5, "linea uno\n---\nlinea | dos".to_string())];
        let todos = generar(&corpus_de_prueba(), &r, &reglas_mixtas());
        for a in &todos {
            assert_eq!(
                a.contenido.lines().filter(|l| *l == "---").count(),
                2,
                "{}",
                a.ruta
            );
        }
    }

    #[test]
    fn solo_las_reglas_aprobadas_aparecen_como_aprobadas() {
        let todos = generar(
            &corpus_de_prueba(),
            &respuestas_completas(),
            &reglas_mixtas(),
        );
        let md = &archivo(&todos, "CLAUDE.md").contenido;
        let aprobadas = seccion(md, "### Aprobadas");
        assert!(aprobadas.contains("Cartera por cliente"));
        assert!(aprobadas.contains("completo"));
        assert!(
            !aprobadas.contains("Márgenes por producto"),
            "propuesta en aprobadas"
        );
        assert!(
            !aprobadas.contains("Clientes y segmentos"),
            "rechazada en aprobadas"
        );
        let pendientes = seccion(md, "### Pendientes");
        assert!(pendientes.contains("Márgenes por producto"));
        assert!(pendientes.contains("pendiente del sí de Martín"));
        assert!(!pendientes.contains("Clientes y segmentos"));
        let rechazadas = seccion(md, "### No compartidas");
        assert!(rechazadas.contains("Clientes y segmentos"));
        assert!(!rechazadas.contains("Cartera por cliente"));
    }

    #[test]
    fn una_regla_aprobada_en_nunca_dice_que_no_se_comparte() {
        let todos = generar(
            &corpus_de_prueba(),
            &respuestas_completas(),
            &reglas_mixtas(),
        );
        let md = &archivo(&todos, "CLAUDE.md").contenido;
        let linea = seccion(md, "### Aprobadas")
            .lines()
            .find(|l| l.contains("Nómina"))
            .expect("falta la linea de nómina");
        assert!(linea.contains("nunca se comparte"), "{linea}");
        assert!(!linea.contains("completo"));
    }

    #[test]
    fn sin_reglas_el_bloque_lo_dice_sin_inventar_nada() {
        let todos = generar(&corpus_de_prueba(), &respuestas_completas(), &[]);
        let md = &archivo(&todos, "CLAUDE.md").contenido;
        assert!(md.contains("## Permisos entre áreas"));
        assert!(seccion(md, "### Aprobadas").contains("Ninguna todavía"));
    }

    #[test]
    fn cartera_aprobada_en_completo_muestra_montos_y_facturas() {
        let todos = generar(
            &corpus_de_prueba(),
            &respuestas_completas(),
            &reglas_mixtas(),
        );
        let decision = &archivo(&todos, RUTAS_ESPERADAS[8]).contenido;
        assert!(decision.contains("$18.400.000"));
        assert!(decision.contains("FAC-1019"));
        let ficha = &archivo(&todos, "CRM/Martín Rey.md").contenido;
        assert!(ficha.contains("FAC-1019") && ficha.contains("$7.900.000"));
    }

    #[test]
    fn cartera_sin_aprobar_no_filtra_montos_ni_facturas_ni_registros_de_finanzas() {
        for reglas in [reglas_sin_cartera_aprobada(), Vec::new()] {
            let todos = generar(&corpus_de_prueba(), &respuestas_completas(), &reglas);
            for ruta in [
                RUTAS_ESPERADAS[8],
                "CRM/Martín Rey.md",
                "CRM/Martín.md",
                "CLAUDE.md",
            ] {
                let t = &archivo(&todos, ruta).contenido;
                for dato in [
                    "18.400.000",
                    "7.900.000",
                    "10.500.000",
                    "FAC-1019",
                    "FAC-1032",
                ] {
                    assert!(!t.contains(dato), "{ruta} filtra {dato}");
                }
            }
            let decision = &archivo(&todos, RUTAS_ESPERADAS[8]).contenido;
            assert!(decision.contains("pendiente del sí de Martín"));
        }
    }

    #[test]
    fn cartera_en_solo_resumen_da_el_total_vencido_sin_detalle() {
        let reglas = vec![regla(
            "r",
            Area::Finanzas,
            Area::Ventas,
            "Cartera por cliente",
            Nivel::SoloResumen,
            "p_martin",
            EstadoRegla::Aprobada,
        )];
        let todos = generar(&corpus_de_prueba(), &respuestas_completas(), &reglas);
        let ficha = &archivo(&todos, "CRM/Martín Rey.md").contenido;
        assert!(ficha.contains("$7.900.000"), "falta el saldo vencido");
        assert!(!ficha.contains("FAC-1019"));
        assert!(!ficha.contains("$10.500.000"));
    }

    #[test]
    fn cartera_en_nunca_cierra_la_puerta() {
        let reglas = vec![regla(
            "r",
            Area::Finanzas,
            Area::Ventas,
            "Cartera por cliente",
            Nivel::Nunca,
            "p_martin",
            EstadoRegla::Aprobada,
        )];
        let todos = generar(&corpus_de_prueba(), &respuestas_completas(), &reglas);
        let decision = &archivo(&todos, RUTAS_ESPERADAS[8]).contenido;
        assert!(!decision.contains("18.400.000") && !decision.contains("FAC-1019"));
        assert!(decision.contains("no comparte la cartera"));
    }

    #[test]
    fn la_decision_cumple_el_schema_del_starter_con_outcome_vacio() {
        let todos = generar(
            &corpus_de_prueba(),
            &respuestas_completas(),
            &reglas_mixtas(),
        );
        let d = archivo(&todos, RUTAS_ESPERADAS[8]);
        let fm = frontmatter(&d.contenido);
        assert!(fm.contains("type: decision"));
        assert!(fm.contains("decision_date: \"2026-11-23\""));
        assert!(fm.contains("outcome: \"\""));
        assert!(fm.contains("memory_class: episodic"));
        assert!(fm.contains("stakes: medium"));
        assert!(fm.contains("speed: deliberate"));
        assert!(fm.contains("last_verified: \"2026-11-23\""));
        let entradas = fm.matches("source_type:").count();
        assert!(entradas >= 2, "pocas fuentes: {entradas}");
        assert!(fm.contains(&format!("source_count: {entradas}")));
        assert!(fm.contains("confidence: "));
        assert!(fm.contains("freshness_days: "));
    }

    #[test]
    fn la_procedencia_solo_usa_tipos_validos_del_schema() {
        const VALIDOS: [&str; 8] = [
            "slack",
            "email",
            "notion",
            "gdoc",
            "whatsapp",
            "calendar",
            "claude-session",
            "manual",
        ];
        let todos = generar(
            &corpus_de_prueba(),
            &respuestas_completas(),
            &reglas_mixtas(),
        );
        let mut total = 0;
        for a in &todos {
            for linea in frontmatter(&a.contenido)
                .lines()
                .filter(|l| l.contains("source_type:"))
            {
                let valor = linea.split("source_type:").nth(1).unwrap().trim();
                assert!(VALIDOS.contains(&valor), "{} usa {valor}", a.ruta);
                total += 1;
            }
        }
        assert!(total >= 6, "muy poca procedencia: {total}");
    }

    #[test]
    fn las_fichas_crm_son_de_personas_y_solo_profesionales() {
        let todos = generar(
            &corpus_de_prueba(),
            &respuestas_completas(),
            &reglas_mixtas(),
        );
        for ruta in [
            "CRM/Martín.md",
            "CRM/Diego.md",
            "CRM/Laura.md",
            "CRM/Paula Ríos.md",
            "CRM/Martín Rey.md",
        ] {
            let a = archivo(&todos, ruta);
            let fm = frontmatter(&a.contenido);
            assert!(fm.contains("type: person"), "{ruta}");
            assert!(fm.contains("company: "), "{ruta}");
        }
        let paula = &archivo(&todos, "CRM/Paula Ríos.md").contenido;
        assert!(paula.contains("relationship: client"));
        assert!(paula.contains("Hotel Casa Verde"));
        assert!(paula.contains("$24.000.000"));
        assert!(paula.contains("4 de diciembre"));
        let martin = &archivo(&todos, "CRM/Martín.md").contenido;
        assert!(martin.contains("relationship: colleague"));
        assert!(
            martin.contains("Márgenes por producto"),
            "debe listar los permisos que decide"
        );
    }

    #[test]
    fn el_mapa_solo_lista_como_conectadas_las_fuentes_recibidas() {
        let todos = generar(
            &corpus_de_prueba(),
            &respuestas_completas(),
            &reglas_mixtas(),
        );
        let mapa = &archivo(&todos, "Mapa/Dónde vive cada cosa.md").contenido;
        assert!(mapa.contains("| Fuente | Ubicación | Dueño | Honguito |"));
        let conectadas = seccion(mapa, "## Fuentes conectadas");
        for f in [
            "Gmail",
            "WhatsApp",
            "Google Drive",
            "Google Calendar",
            "Slack",
            "Reuniones",
        ] {
            assert!(conectadas.contains(f), "falta {f}");
        }
        assert!(!conectadas.contains("Zoom"));
        assert!(seccion(mapa, "## Sin conectar").contains("Zoom"));
        assert!(mapa.contains("Lista de precios 2026"));
        assert!(mapa.contains("Subir 6 % el precio del café desde enero"));
    }

    #[test]
    fn zoom_conectado_pasa_a_la_tabla() {
        let mut fuentes = fuentes_conectadas();
        fuentes.push(Fuente::Zoom);
        let todos = archivos_onboarding(&corpus_de_prueba(), &[], &fuentes, &reglas_mixtas(), HOY);
        let mapa = &archivo(&todos, "Mapa/Dónde vive cada cosa.md").contenido;
        assert!(seccion(mapa, "## Fuentes conectadas").contains("Zoom"));
        assert!(!mapa.contains("## Sin conectar"));
    }

    #[test]
    fn no_muta_las_entradas_y_es_determinista() {
        let (c, r, f, reglas) = (
            corpus_de_prueba(),
            respuestas_completas(),
            fuentes_conectadas(),
            reglas_mixtas(),
        );
        let (c0, r0, f0, reglas0) = (c.clone(), r.clone(), f.clone(), reglas.clone());
        let a = archivos_onboarding(&c, &r, &f, &reglas, HOY);
        let b = archivos_onboarding(&c, &r, &f, &reglas, HOY);
        assert_eq!(c, c0);
        assert_eq!(r, r0);
        assert_eq!(f, f0);
        assert_eq!(reglas, reglas0);
        assert_eq!(a, b);
    }

    #[test]
    fn el_orden_de_las_fuentes_no_cambia_el_resultado() {
        let mut al_reves = fuentes_conectadas();
        al_reves.reverse();
        let a = archivos_onboarding(
            &corpus_de_prueba(),
            &[],
            &fuentes_conectadas(),
            &reglas_mixtas(),
            HOY,
        );
        let b = archivos_onboarding(&corpus_de_prueba(), &[], &al_reves, &reglas_mixtas(), HOY);
        assert_eq!(a, b);
    }

    #[test]
    fn valores_con_dos_puntos_van_entre_comillas_en_el_frontmatter() {
        let mut c = corpus_de_prueba();
        c.clientes[0].nombre = "Hotel: Casa \"Verde\"".to_string();
        let todos = generar(&c, &[], &reglas_mixtas());
        let fm = frontmatter(&archivo(&todos, "CRM/Paula Ríos.md").contenido).to_string();
        assert!(
            fm.contains("company: \"Hotel: Casa \\\"Verde\\\"\""),
            "{fm}"
        );
    }
}
