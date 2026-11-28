//! Respuestas, hallazgos, casos de uso y mapa. Todas las funciones son puras: reciben datos y devuelven datos nuevos.
//!
//! Nada de lo que se muestra está escrito a mano: los días de silencio salen de las fechas, la deuda de las
//! facturas, los plazos de las etiquetas de los registros (ver la nota de corpus.rs) y las citas de los
//! registros reales del corpus.

use crate::fecha::Fecha;
use crate::formato::pct_texto;
use crate::model::{
    Accion, Area, Brief, Cita, Cliente, ClienteFrio, Corpus, Decision, DecisionDescuento, Etapa,
    Factura, Fuente, Hallazgo, Hilo, Mapa, Nivel, Nodo, NodoMapa, Pedido, Registro, ReglaCompartir,
    Respuesta, TipoAccion, Tono,
};
use crate::permisos::nivel_para;

/// Días sin respuesta desde los que un cliente se considera frío.
const DIAS_FRIO: i64 = 14;
/// Descuento máximo mientras el cliente tenga facturas vencidas.
const DESCUENTO_CON_DEUDA: u8 = 5;
/// Descuento máximo para un cliente al día.
const DESCUENTO_TOPE: u8 = 10;
const FIRMA: &str = "Un abrazo, Sofía";
const TEXTO_NO_SE: &str = "No encuentro eso en el cerebro de Andina Alimentos, así que no te voy a inventar una respuesta. Busqué en 12.480 correos, 1.204 archivos y 186 reuniones.";
/// Quién recibe lo que el cerebro no sabe.
const DERIVAR_A: &str = "Morel";
/// Lo que Ventas lee de la cartera de Finanzas, para emparejar con `permisos::nivel_para`.
const DATO_CARTERA: &str = "cartera";
/// Lo que se le dice a Sofía cuando Finanzas todavía no comparte la cartera.
const TEXTO_SIN_CARTERA: &str =
    "Finanzas todavía no comparte la cartera con Ventas. Pídele el sí a Martín en Permisos.";
/// El honguito de Finanzas, a quien se deriva lo de cartera mientras no esté compartida.
const DERIVAR_CARTERA: &str = "Reishi";
/// Cómo se cita la hoja de cartera cuando Finanzas comparte solo un resumen.
const DETALLE_RESUMEN_CARTERA: &str = "Resumen de la cartera";
/// Palabras que abren el nombre de un cliente y no lo identifican.
const GENERICAS: [&str; 6] = [
    "hotel",
    "cafe",
    "restaurante",
    "panaderia",
    "hostal",
    "mercado",
];

/// Totales de la empresa por fuente (Conexiones del material): correos, archivos, reuniones, canales, grupos, calendarios.
const CONTEOS: [(Fuente, u32); 7] = [
    (Fuente::Gmail, 12_480),
    (Fuente::Drive, 1_204),
    (Fuente::Reunion, 186),
    (Fuente::Slack, 3),
    (Fuente::WhatsApp, 2),
    (Fuente::Calendar, 2),
    (Fuente::Zoom, 0),
];
/// Subconjunto de cada fuente que toca a ventas (el peso del nodo de cada fuente en el mapa).
const EN_VENTAS: [(Fuente, u32); 7] = [
    (Fuente::Gmail, 3_960),
    (Fuente::Drive, 214),
    (Fuente::Reunion, 38),
    (Fuente::Slack, 1),
    (Fuente::WhatsApp, 1),
    (Fuente::Calendar, 1),
    (Fuente::Zoom, 0),
];
/// Dónde vive cada cosa: tema, ubicación y las fuentes que hacen falta (basta una) para mostrarlo.
const DONDE_VIVE: [(&str, &str, &[Fuente]); 5] = [
    (
        "Precios",
        "Drive > Ventas > Lista de precios 2026",
        &[Fuente::Drive],
    ),
    (
        "Acuerdos con clientes",
        "Correo y WhatsApp",
        &[Fuente::Gmail, Fuente::WhatsApp],
    ),
    (
        "Cartera",
        "Drive > Finanzas > Hoja de cartera (Reishi, Martín)",
        &[Fuente::Drive],
    ),
    (
        "Entregas",
        "Slack #bodega (Bolete, Diego)",
        &[Fuente::Slack],
    ),
    ("Decisiones", "Actas del comité (Celia)", &[Fuente::Reunion]),
];
const FUENTES_DEL_MAPA: [Fuente; 7] = [
    Fuente::Gmail,
    Fuente::WhatsApp,
    Fuente::Drive,
    Fuente::Calendar,
    Fuente::Slack,
    Fuente::Reunion,
    Fuente::Zoom,
];

// ---------------------------------------------------------------------------------------------
// Texto

fn pesos(n: u64) -> String {
    let digitos = n.to_string();
    let mut con_puntos = String::new();
    for (i, ch) in digitos.chars().enumerate() {
        if i > 0 && (digitos.len() - i).is_multiple_of(3) {
            con_puntos.push('.');
        }
        con_puntos.push(ch);
    }
    format!("${con_puntos}")
}

/// "10 de noviembre" (sin el día de la semana).
fn dia_mes(f: Fecha) -> String {
    let largo = f.texto_largo();
    match largo.split_once(' ') {
        Some((_, resto)) => resto.to_string(),
        None => largo,
    }
}

fn dias_texto(n: i64) -> String {
    if n == 1 {
        "1 día".to_string()
    } else {
        format!("{n} días")
    }
}

fn cantidad_facturas(n: usize) -> String {
    match n {
        1 => "una factura".to_string(),
        2 => "dos facturas".to_string(),
        3 => "tres facturas".to_string(),
        _ => format!("{n} facturas"),
    }
}

fn cantidad_clientes(n: usize) -> String {
    match n {
        1 => "Un cliente".to_string(),
        2 => "Dos clientes".to_string(),
        3 => "Tres clientes".to_string(),
        _ => format!("{n} clientes"),
    }
}

fn primer_nombre(nombre: &str) -> &str {
    nombre.split_whitespace().next().unwrap_or(nombre)
}

fn mayuscula_inicial(s: &str) -> String {
    let mut letras = s.chars();
    match letras.next() {
        Some(p) => p.to_uppercase().chain(letras).collect(),
        None => String::new(),
    }
}

fn minuscula_inicial(s: &str) -> String {
    let mut letras = s.chars();
    match letras.next() {
        Some(p) => p.to_lowercase().chain(letras).collect(),
        None => String::new(),
    }
}

/// Minúsculas, sin tildes y sin signos: "¿Cuánto nos debe Café Altura?" pasa a "cuanto nos debe cafe altura".
fn normalizar(texto: &str) -> String {
    let limpio: String = texto
        .chars()
        .flat_map(char::to_lowercase)
        .map(|ch| match ch {
            'á' | 'à' | 'ä' => 'a',
            'é' | 'è' | 'ë' => 'e',
            'í' | 'ì' | 'ï' => 'i',
            'ó' | 'ò' | 'ö' => 'o',
            'ú' | 'ù' | 'ü' => 'u',
            'ñ' => 'n',
            otro if otro.is_alphanumeric() => otro,
            _ => ' ',
        })
        .collect();
    limpio.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn canal_texto(f: Fuente) -> &'static str {
    match f {
        Fuente::Gmail => "correo",
        Fuente::WhatsApp => "WhatsApp",
        Fuente::Drive => "Drive",
        Fuente::Calendar => "Calendar",
        Fuente::Slack => "Slack",
        Fuente::Reunion => "reunión",
        Fuente::Zoom => "Zoom",
    }
}

fn nombre_fuente(f: Fuente) -> &'static str {
    match f {
        Fuente::Gmail => "Gmail",
        Fuente::WhatsApp => "WhatsApp",
        Fuente::Drive => "Google Drive",
        Fuente::Calendar => "Google Calendar",
        Fuente::Slack => "Slack",
        Fuente::Reunion => "Reuniones",
        Fuente::Zoom => "Zoom",
    }
}

fn slug_fuente(f: Fuente) -> &'static str {
    match f {
        Fuente::Gmail => "gmail",
        Fuente::WhatsApp => "whatsapp",
        Fuente::Drive => "drive",
        Fuente::Calendar => "calendar",
        Fuente::Slack => "slack",
        Fuente::Reunion => "reunion",
        Fuente::Zoom => "zoom",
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

fn honguito_de(a: Area) -> &'static str {
    match a {
        Area::Direccion => "Celia",
        Area::Ventas => "Truffle",
        Area::Finanzas => "Reishi",
        Area::Operaciones => "Bolete",
        Area::Marketing => "Spore",
        Area::Legal => "Muscaria",
        Area::Personas => "Shiitake",
    }
}

fn nombre_tema(slug: &str) -> String {
    match slug {
        "acuerdos" => "Acuerdos con clientes".to_string(),
        "personas" => "Personas y manual".to_string(),
        otro => mayuscula_inicial(otro),
    }
}

/// Quita repetidos conservando el primero de cada clave y el orden.
fn sin_repetidos<T, K: PartialEq>(items: Vec<T>, clave: impl Fn(&T) -> K) -> Vec<T> {
    let mut vistos: Vec<K> = Vec::new();
    let mut salida = Vec::new();
    for item in items {
        let k = clave(&item);
        if !vistos.contains(&k) {
            vistos.push(k);
            salida.push(item);
        }
    }
    salida
}

// ---------------------------------------------------------------------------------------------
// Acceso a los datos

fn etiqueta<'a>(r: &'a Registro, clave: &str) -> Option<&'a str> {
    r.etiquetas.iter().find_map(|e| match e.split_once(':') {
        Some((k, v)) if k == clave => Some(v),
        _ => None,
    })
}

fn tiene(r: &Registro, marca: &str) -> bool {
    r.etiquetas.iter().any(|e| e == marca)
}

fn fecha_etiqueta(r: &Registro, clave: &str) -> Option<Fecha> {
    let texto = etiqueta(r, clave)?;
    let mut partes = texto.split('-');
    let anio = partes.next()?.parse().ok()?;
    let mes = partes.next()?.parse().ok()?;
    let dia = partes.next()?.parse().ok()?;
    Some(Fecha::new(anio, mes, dia))
}

fn cliente_por_id<'a>(c: &'a Corpus, id: &str) -> Option<&'a Cliente> {
    c.clientes.iter().find(|x| x.id == id)
}

/// Registros del cliente, del más viejo al más nuevo.
fn historial<'a>(c: &'a Corpus, id: &str) -> Vec<&'a Registro> {
    let mut hist: Vec<&Registro> = c
        .registros
        .iter()
        .filter(|r| r.cliente_id.as_deref() == Some(id))
        .collect();
    hist.sort_by_key(|r| r.fecha);
    hist
}

fn pedidos_de<'a>(c: &'a Corpus, id: &str) -> Vec<&'a Pedido> {
    let mut ps: Vec<&Pedido> = c.pedidos.iter().filter(|p| p.cliente_id == id).collect();
    ps.sort_by_key(|p| p.fecha);
    ps
}

fn facturas_abiertas<'a>(c: &'a Corpus, id: &str) -> Vec<&'a Factura> {
    let mut fs: Vec<&Factura> = c
        .facturas
        .iter()
        .filter(|f| f.cliente_id == id && !f.pagada)
        .collect();
    fs.sort_by_key(|f| f.vence);
    fs
}

fn dias_vencida(f: &Factura, hoy: Fecha) -> i64 {
    f.vence.dias_hasta(hoy)
}

fn facturas_vencidas<'a>(c: &'a Corpus, id: &str, hoy: Fecha) -> Vec<&'a Factura> {
    facturas_abiertas(c, id)
        .into_iter()
        .filter(|f| dias_vencida(f, hoy) > 0)
        .collect()
}

fn es_hotel(cli: &Cliente) -> bool {
    cli.segmento == "Hotel" || cli.segmento == "Hostal"
}

fn registro_con<'a>(c: &'a Corpus, fuente: Fuente, marca: &str) -> Option<&'a Registro> {
    c.registros
        .iter()
        .filter(|r| r.fuente == fuente && tiene(r, marca))
        .max_by_key(|r| r.fecha)
}

fn lista_precios(c: &Corpus) -> Option<&Registro> {
    c.registros
        .iter()
        .find(|r| etiqueta(r, "precio_lista").is_some())
}

fn precio_lista(c: &Corpus) -> Option<u64> {
    etiqueta(lista_precios(c)?, "precio_lista")?.parse().ok()
}

fn hoja_cartera(c: &Corpus) -> Option<&Registro> {
    registro_con(c, Fuente::Drive, "tema:cartera")
}

fn voz(c: &Corpus) -> Option<&Registro> {
    c.registros.iter().find(|r| tiene(r, "voz"))
}

/// Decisión de subir el precio y el porcentaje que trae el título ("Subir 6 % el precio...").
fn subida_de_precio(c: &Corpus) -> Option<(&Decision, u8)> {
    c.decisiones.iter().find_map(|d| {
        let n = normalizar(&d.titulo);
        if !(n.contains("subir") && n.contains("precio")) {
            return None;
        }
        let pct = d
            .titulo
            .split_once('%')?
            .0
            .split_whitespace()
            .last()?
            .parse()
            .ok()?;
        Some((d, pct))
    })
}

fn acta_de<'a>(c: &'a Corpus, d: &Decision) -> Option<&'a Registro> {
    c.registros
        .iter()
        .find(|r| r.fuente == Fuente::Reunion && tiene(r, "tema:decisiones") && r.fecha == d.fecha)
}

fn cita(r: &Registro, detalle: &str) -> Cita {
    Cita {
        registro_id: r.id.clone(),
        fuente: r.fuente,
        ubicacion: r.ubicacion.clone(),
        detalle: detalle.to_string(),
    }
}

fn citas_unicas(citas: Vec<Cita>) -> Vec<Cita> {
    sin_repetidos(citas, |c| c.registro_id.clone())
}

/// "Paula Ríos <compras@hotelcasaverde.co>" si algún registro trae el correo, si no el nombre.
fn destinatario(cli: &Cliente, hist: &[&Registro], por_correo: bool) -> String {
    let correo = hist.iter().rev().find_map(|r| etiqueta(r, "correo"));
    match (por_correo, correo) {
        (true, Some(mail)) => format!("{} <{mail}>", cli.contacto),
        _ => cli.contacto.clone(),
    }
}

/// "La FAC-1019 por $7.900.000 venció el 10 de noviembre, y la FAC-1032 por $10.500.000 vence el 28 de noviembre."
fn frase_facturas(fs: &[&Factura], hoy: Fecha) -> String {
    let partes: Vec<String> = fs
        .iter()
        .map(|f| {
            let verbo = if dias_vencida(f, hoy) > 0 {
                "venció"
            } else {
                "vence"
            };
            format!(
                "la {} por {} {verbo} el {}",
                f.id,
                pesos(f.monto),
                dia_mes(f.vence)
            )
        })
        .collect();
    let unido = match partes.split_last() {
        None => String::new(),
        Some((ultima, [])) => ultima.clone(),
        Some((ultima, resto)) => format!("{}, y {ultima}", resto.join(", ")),
    };
    format!("{}.", mayuscula_inicial(&unido))
}

/// "la FAC-1019" o "la FAC-1019 y la FAC-1032".
fn nombres_facturas(fs: &[&Factura]) -> String {
    fs.iter()
        .map(|f| format!("la {}", f.id))
        .collect::<Vec<_>>()
        .join(" y ")
}

fn total(fs: &[&Factura]) -> u64 {
    fs.iter().map(|f| f.monto).sum()
}

/// Cuánto de la cartera de Finanzas puede ver Ventas según las reglas aprobadas.
fn nivel_cartera(reglas: &[ReglaCompartir]) -> Nivel {
    nivel_para(reglas, Area::Finanzas, Area::Ventas, DATO_CARTERA)
}

/// La hoja de cartera como fuente, solo si Ventas puede leerla. Con un resumen se cita como resumen.
fn cita_cartera(c: &Corpus, nivel: Nivel, detalle: &str) -> Option<Cita> {
    let detalle = match nivel {
        Nivel::Nunca => return None,
        Nivel::SoloResumen => DETALLE_RESUMEN_CARTERA,
        Nivel::Completo => detalle,
    };
    hoja_cartera(c).map(|r| cita(r, detalle))
}

fn accion(
    id: String,
    tipo: TipoAccion,
    agente: &str,
    para: String,
    asunto: String,
    cuerpo: String,
    fuentes: Vec<Cita>,
) -> Accion {
    Accion {
        id,
        tipo,
        agente: agente.to_string(),
        para,
        asunto,
        cuerpo,
        fuentes: citas_unicas(fuentes),
        requiere_si_de: None,
    }
}

// ---------------------------------------------------------------------------------------------
// Borradores (un solo constructor por borrador, con id estable)

fn tipo_por_canal(canal: Fuente) -> TipoAccion {
    match canal {
        Fuente::WhatsApp => TipoAccion::BorradorWhatsApp,
        _ => TipoAccion::BorradorCorreo,
    }
}

/// Seguimiento de Truffle a un cliente, en el tono de Sofía y por el canal del cliente.
fn borrador_seguimiento(c: &Corpus, cli: &Cliente, hoy: Fecha) -> Accion {
    let hist = historial(c, &cli.id);
    let nombre = primer_nombre(&cli.contacto);
    let tipo = tipo_por_canal(cli.canal_preferido);
    let mut citas: Vec<Cita> = voz(c)
        .map(|v| cita(v, "Tu forma de escribir"))
        .into_iter()
        .collect();
    let (asunto, cuerpo) = texto_seguimiento(c, cli, &hist, hoy, &mut citas).unwrap_or_else(|| {
        (
            format!("Seguimiento con {}", cli.nombre),
            format!("Hola {nombre}, ¿cómo vamos? Quedo atenta a lo que necesites. {FIRMA}"),
        )
    });
    if let Some(ultimo) = hist.last() {
        citas.push(cita(ultimo, &ultimo.titulo));
    }
    accion(
        format!("acc-seguimiento-{}", cli.id),
        tipo,
        "Truffle",
        destinatario(cli, &hist, tipo == TipoAccion::BorradorCorreo),
        asunto,
        cuerpo,
        citas,
    )
}

fn texto_seguimiento(
    c: &Corpus,
    cli: &Cliente,
    hist: &[&Registro],
    hoy: Fecha,
    citas: &mut Vec<Cita>,
) -> Option<(String, String)> {
    let nombre = primer_nombre(&cli.contacto);
    let ultimo = hist.last()?;
    let dias = ultimo.fecha.dias_hasta(hoy);
    if let Some(llamada) = hist
        .iter()
        .rev()
        .find(|r| etiqueta(r, "precio_kilo").is_some())
    {
        let kilos = etiqueta(llamada, "kg_mes")?;
        let precio: u64 = etiqueta(llamada, "precio_kilo")?.parse().ok()?;
        let entrega = etiqueta(llamada, "entrega")?;
        let cuando = if llamada.fecha == hoy {
            "de hoy".to_string()
        } else {
            format!("del {}", dia_mes(llamada.fecha))
        };
        citas.push(cita(llamada, "Precio y entrega acordados en la llamada"));
        if let Some(lista) = lista_precios(c) {
            citas.push(cita(lista, "Precio de lista del café de origen"));
        }
        let alias = cli
            .nombre
            .split_once(' ')
            .map_or(cli.nombre.as_str(), |(_, r)| r);
        return Some((
            format!("Precio por volumen para {alias}"),
            format!(
                "Hola {nombre}, Gracias por la llamada {cuando}. Como hablamos, para {kilos} kg al mes de café de origen te podemos dejar el kilo en {}, con entrega semanal los {entrega}. Te adjunto la ficha técnica y dos referencias de hoteles que ya trabajan con nosotros. ¿Te parece si lo revisamos el jueves? {FIRMA}",
                pesos(precio)
            ),
        ));
    }
    let pedidos = pedidos_de(c, &cli.id);
    let par = match (cli.etapa, pedidos.last()) {
        (Etapa::Contacto, _) => (
            format!("Propuesta para {}", cli.nombre),
            format!(
                "Hola {nombre}, gracias por la reunión del {}. Esta semana te envío la propuesta con los precios de la Lista de precios 2026. ¿Hay algo que quieras que incluya? {FIRMA}",
                dia_mes(ultimo.fecha)
            ),
        ),
        (Etapa::Ganado, Some(p)) => (
            format!("Tu próximo pedido de {}", minuscula_inicial(&p.producto)),
            format!(
                "Hola {nombre}, ¿cómo vamos con el pedido de {}? Tu último pedido fue el {} (hace {}). Si quieres, te dejo listo el de siempre: {} kg. {FIRMA}",
                minuscula_inicial(&p.producto),
                dia_mes(p.fecha),
                dias_texto(p.fecha.dias_hasta(hoy)),
                p.kilos
            ),
        ),
        (Etapa::Ganado, None) => (
            "Tu primer despacho con Andina".to_string(),
            format!(
                "Hola {nombre}, quería confirmar que tu primer despacho salga como esperas. ¿Hay algo que ajustar? {FIRMA}"
            ),
        ),
        _ => (
            format!("Seguimiento a la propuesta para {}", cli.nombre),
            format!(
                "Hola {nombre}, hace {} te envié la propuesta del {} para {} y no quiero que se pierda entre tus mensajes. ¿Pudiste revisarla? Si te sirve, la repasamos en una llamada de 15 minutos esta semana. {FIRMA}",
                dias_texto(dias),
                dia_mes(ultimo.fecha),
                cli.nombre
            ),
        ),
    };
    Some(par)
}

/// Recordatorio de pago de Reishi por las facturas abiertas de un cliente con alguna vencida.
/// Sin permiso sobre la cartera no hay recordatorio; con un resumen solo lleva el total vencido.
fn recordatorio_pago(c: &Corpus, cli: &Cliente, hoy: Fecha, nivel: Nivel) -> Option<Accion> {
    if nivel == Nivel::Nunca {
        return None;
    }
    let vencidas = facturas_vencidas(c, &cli.id, hoy);
    let primera = vencidas.first()?;
    let hist = historial(c, &cli.id);
    let abiertas = facturas_abiertas(c, &cli.id);
    let promesa = hist
        .iter()
        .rev()
        .find_map(|r| etiqueta(r, "promesa_pago").map(|p| (*r, p)));
    let frase_promesa = promesa
        .map(|(r, p)| format!(" Nos escribiste el {} que pagaban «{p}».", dia_mes(r.fecha)))
        .unwrap_or_default();
    let mut citas: Vec<Cita> = cita_cartera(c, nivel, "Facturas abiertas del cliente")
        .into_iter()
        .collect();
    citas.extend(promesa.map(|(r, _)| cita(r, "Promesa de pago")));
    let (asunto, deuda) = match nivel {
        Nivel::Completo => (
            format!("Recordatorio de pago, {}", primera.id),
            frase_facturas(&abiertas, hoy),
        ),
        _ => (
            "Recordatorio de pago".to_string(),
            format!("Tienes un saldo vencido de {}.", pesos(total(&vencidas))),
        ),
    };
    Some(accion(
        format!("acc-recordatorio-{}", cli.id),
        TipoAccion::BorradorCorreo,
        "Reishi",
        destinatario(cli, &hist, true),
        asunto,
        format!(
            "Hola {}, te escribo de Andina Alimentos. {deuda}{frase_promesa} ¿Nos confirmas la fecha de pago? Gracias, Sofía",
            primer_nombre(&cli.contacto)
        ),
        citas,
    ))
}

/// Texto del pedido a Martín según lo que Ventas puede ver de la cartera.
/// Sin permiso no se sabe quién debe: el pedido nace solo del descuento que pidió el cliente.
fn texto_pedido_a_martin(
    c: &Corpus,
    cli: &Cliente,
    hoy: Fecha,
    nivel: Nivel,
    pct: &str,
) -> Option<(String, String)> {
    let pct = pct_texto(pct);
    if nivel == Nivel::Nunca {
        return Some((
            format!("{} pide {pct}: ¿está al día?", cli.nombre),
            format!(
                "Martín, {} pide {pct} de descuento y Ventas no ve la cartera. ¿Me confirmas si está al día antes de que le responda? Gracias, Sofía",
                cli.nombre
            ),
        ));
    }
    let vencidas = facturas_vencidas(c, &cli.id, hoy);
    let primera = vencidas.first()?;
    if nivel == Nivel::SoloResumen {
        return Some((
            format!("{} pide {pct}: ¿ya pagó lo vencido?", cli.nombre),
            format!(
                "Martín, {} pide {pct} de descuento y tiene {} vencidos. ¿Me confirmas si ya pagó antes de que le responda? Gracias, Sofía",
                cli.nombre,
                pesos(total(&vencidas))
            ),
        ));
    }
    Some((
        format!("{} pide {pct}: ¿ya pagó la {}?", cli.nombre, primera.id),
        format!(
            "Martín, {} pide {pct} de descuento y la {} lleva {} vencida. ¿Me confirmas si ya pagó antes de que le responda? Gracias, Sofía",
            cli.nombre,
            primera.id,
            dias_texto(dias_vencida(primera, hoy))
        ),
    ))
}

/// Pide el sí de Martín (finanzas) antes de responder un descuento a un cliente con deuda.
fn pedido_a_martin(c: &Corpus, cli: &Cliente, hoy: Fecha, nivel: Nivel) -> Option<Accion> {
    let hist = historial(c, &cli.id);
    let pedido = hist
        .iter()
        .rev()
        .find(|r| etiqueta(r, "pide_descuento").is_some())?;
    let pct = etiqueta(pedido, "pide_descuento")?;
    let (asunto, cuerpo) = texto_pedido_a_martin(c, cli, hoy, nivel, pct)?;
    let mut citas = vec![cita(pedido, "Pidió descuento en el próximo pedido")];
    citas.extend(cita_cartera(c, nivel, "Facturas abiertas del cliente"));
    let base = accion(
        format!("acc-pedido-martin-{}", cli.id),
        TipoAccion::PedirAprobacion,
        "Truffle",
        "Martín (finanzas)".to_string(),
        asunto,
        cuerpo,
        citas,
    );
    Some(Accion {
        requiere_si_de: Some("martin".to_string()),
        ..base
    })
}

// ---------------------------------------------------------------------------------------------
// Primer día

/// Los hallazgos del primer día. Los que se apoyan en la cartera de Finanzas dependen de `reglas`:
/// sin permiso no traen facturas, montos ni días, y con un resumen solo el total vencido.
pub fn hallazgos_primer_dia(c: &Corpus, hoy: Fecha, reglas: &[ReglaCompartir]) -> Vec<Hallazgo> {
    let nivel = nivel_cartera(reglas);
    [
        hallazgo_plazo(c, hoy),
        hallazgo_descuento_con_deuda(c, hoy, nivel),
        hallazgo_hotel_sin_respuesta(c, hoy),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// Un cliente en negociación con un plazo que todavía no vence.
fn hallazgo_plazo(c: &Corpus, hoy: Fecha) -> Option<Hallazgo> {
    c.clientes
        .iter()
        .filter(|cli| cli.etapa == Etapa::Negociacion)
        .find_map(|cli| {
            let hist = historial(c, &cli.id);
            let con_plazo = hist
                .iter()
                .rev()
                .find(|r| fecha_etiqueta(r, "plazo").is_some())?;
            let plazo = fecha_etiqueta(con_plazo, "plazo")?;
            let falta = hoy.dias_hasta(plazo);
            if falta < 0 {
                return None;
            }
            let precio = hist
                .iter()
                .rev()
                .find_map(|r| etiqueta(r, "precio_kilo"))
                .and_then(|p| p.parse::<u64>().ok())
                .map(|p| format!(" Truffle dejó un borrador con {} el kilo", pesos(p)))
                .unwrap_or_else(|| " Truffle dejó un borrador".to_string());
            let entrega = hist
                .iter()
                .rev()
                .find_map(|r| etiqueta(r, "entrega"))
                .map(|e| format!(" y entrega los {e}"))
                .unwrap_or_default();
            let comparando = hist
                .iter()
                .rev()
                .find_map(|r| etiqueta(r, "competencia"))
                .map(|x| format!("compara con {x}"))
                .unwrap_or_else(|| "decide".to_string());
            let objetivo = if es_hotel(cli) {
                " Es uno de tus 3 hoteles nuevos del Plan 2026."
            } else {
                ""
            };
            let mut citas: Vec<Cita> = hist
                .iter()
                .rev()
                .filter(|r| fecha_etiqueta(r, "plazo").is_some())
                .map(|r| cita(r, &r.titulo))
                .collect();
            citas.extend(lista_precios(c).map(|r| cita(r, "Precio de lista del café de origen")));
            Some(Hallazgo {
                id: format!("h-plazo-{}", cli.id),
                titulo: format!("{} decide el {}", cli.nombre, dia_mes(plazo)),
                detalle: format!(
                    "{} {comparando} hasta el {} (faltan {}).{precio}{entrega}.{objetivo}",
                    cli.contacto,
                    dia_mes(plazo),
                    dias_texto(falta)
                ),
                tono: Tono::Atencion,
                cliente_id: Some(cli.id.clone()),
                fuentes: citas_unicas(citas),
                accion: Some(borrador_seguimiento(c, cli, hoy)),
            })
        })
}

/// Un cliente que pide descuento. Con permiso sobre la cartera, además, debe facturas vencidas.
fn hallazgo_descuento_con_deuda(c: &Corpus, hoy: Fecha, nivel: Nivel) -> Option<Hallazgo> {
    c.clientes.iter().find_map(|cli| {
        let hist = historial(c, &cli.id);
        let pedido = hist
            .iter()
            .rev()
            .find(|r| etiqueta(r, "pide_descuento").is_some())?;
        let pct = etiqueta(pedido, "pide_descuento")?;
        let cita_pedido = cita(
            pedido,
            &format!("Pide {} en el próximo pedido", pct_texto(pct)),
        );
        if nivel == Nivel::Nunca {
            return Some(Hallazgo {
                id: format!("h-descuento-{}", cli.id),
                titulo: format!("{} pide {} de descuento", cli.nombre, pct_texto(pct)),
                detalle: TEXTO_SIN_CARTERA.to_string(),
                tono: Tono::Atencion,
                cliente_id: Some(cli.id.clone()),
                fuentes: vec![cita_pedido],
                accion: None,
            });
        }
        let vencidas = facturas_vencidas(c, &cli.id, hoy);
        let primera = vencidas.first()?;
        let promesa = hist
            .iter()
            .rev()
            .find_map(|r| etiqueta(r, "promesa_pago").map(|p| (*r, p)));
        let mut citas = vec![cita_pedido];
        citas.extend(cita_cartera(c, nivel, "Facturas abiertas del cliente"));
        let (titulo, detalle) = if nivel == Nivel::SoloResumen {
            (
                format!(
                    "{} pide {} de descuento, pero tiene {} vencidos",
                    cli.nombre,
                    pct_texto(pct),
                    pesos(total(&vencidas))
                ),
                "Finanzas comparte solo un resumen. No conviene dar descuento antes de cobrar."
                    .to_string(),
            )
        } else {
            citas.extend(promesa.map(|(r, _)| cita(r, "Promesa de pago")));
            detalle_descuento_con_deuda(c, cli, pct, primera, promesa, hoy)
        };
        Some(Hallazgo {
            id: format!("h-descuento-{}", cli.id),
            titulo,
            detalle,
            tono: Tono::Riesgo,
            cliente_id: Some(cli.id.clone()),
            fuentes: citas_unicas(citas),
            accion: recordatorio_pago(c, cli, hoy, nivel),
        })
    })
}

/// Título y detalle con la cartera completa: facturas, días vencidos y la promesa incumplida.
fn detalle_descuento_con_deuda(
    c: &Corpus,
    cli: &Cliente,
    pct: &str,
    primera: &Factura,
    promesa: Option<(&Registro, &str)>,
    hoy: Fecha,
) -> (String, String) {
    let pct = pct_texto(pct);
    let abiertas = facturas_abiertas(c, &cli.id);
    let proxima = abiertas
        .iter()
        .find(|f| dias_vencida(f, hoy) <= 0)
        .map(|f| format!(" y la {} vence el {}", f.id, dia_mes(f.vence)))
        .unwrap_or_default();
    let frase_promesa = promesa
        .map(|(r, p)| {
            format!(
                " {} prometió pagar «{p}» el {} y no pagó.",
                cli.contacto,
                dia_mes(r.fecha)
            )
        })
        .unwrap_or_default();
    (
        format!(
            "{} pide {pct} de descuento, pero debe {}",
            cli.nombre,
            pesos(total(&abiertas))
        ),
        format!(
            "La {} lleva {} vencida{proxima}.{frase_promesa} No conviene dar descuento antes de cobrar.",
            primera.id,
            dias_texto(dias_vencida(primera, hoy))
        ),
    )
}

/// El hotel con propuesta enviada que sigue vivo (sin respuesta, pero todavía no frío).
fn hallazgo_hotel_sin_respuesta(c: &Corpus, hoy: Fecha) -> Option<Hallazgo> {
    c.clientes
        .iter()
        .filter(|cli| es_hotel(cli) && cli.etapa == Etapa::Propuesta)
        .filter_map(|cli| {
            let ultimo = *historial(c, &cli.id).last()?;
            let dias = ultimo.fecha.dias_hasta(hoy);
            (tiene(ultimo, "enviado") && (1..DIAS_FRIO).contains(&dias)).then_some((cli, ultimo, dias))
        })
        .max_by_key(|(cli, _, _)| cli.valor)
        .map(|(cli, ultimo, dias)| {
            let meta = c
                .registros
                .iter()
                .find(|r| r.fuente == Fuente::Slack && r.area == Area::Ventas);
            let mut citas = vec![cita(ultimo, "Propuesta enviada")];
            citas.extend(meta.map(|r| cita(r, "Meta de 3 hoteles nuevos")));
            Hallazgo {
                id: format!("h-sin-respuesta-{}", cli.id),
                titulo: format!("{} no responde tu propuesta", cli.nombre),
                detalle: format!(
                    "{} recibió la propuesta de {} el {} y no ha respondido ({}). Es tu siguiente hotel para llegar a los 3 hoteles nuevos del Plan 2026.",
                    cli.contacto,
                    pesos(cli.valor),
                    dia_mes(ultimo.fecha),
                    dias_texto(dias)
                ),
                tono: Tono::Atencion,
                cliente_id: Some(cli.id.clone()),
                fuentes: citas_unicas(citas),
                accion: Some(borrador_seguimiento(c, cli, hoy)),
            }
        })
}

// ---------------------------------------------------------------------------------------------
// Clientes que se enfrían

/// Clientes sin respuesta desde hace `dias_minimos` o más. Nada de lo que muestra viene de la cartera
/// de Finanzas, así que `_reglas` no cambia el resultado: la prueba `cartera_por_nivel` lo vigila
/// con todos los niveles y la firma queda lista por si un texto futuro la necesita.
pub fn clientes_enfriandose(
    c: &Corpus,
    hoy: Fecha,
    dias_minimos: i64,
    _reglas: &[ReglaCompartir],
) -> Vec<ClienteFrio> {
    clientes_frios(c, hoy, dias_minimos)
}

fn clientes_frios(c: &Corpus, hoy: Fecha, dias_minimos: i64) -> Vec<ClienteFrio> {
    let mut frios: Vec<ClienteFrio> = c
        .clientes
        .iter()
        .filter_map(|cli| cliente_frio(c, cli, hoy, dias_minimos))
        .collect();
    frios.sort_by_key(|f| std::cmp::Reverse(f.dias_silencio));
    frios
}

fn cliente_frio(c: &Corpus, cli: &Cliente, hoy: Fecha, dias_minimos: i64) -> Option<ClienteFrio> {
    let hist = historial(c, &cli.id);
    let ultimo = *hist.last()?;
    if !tiene(ultimo, "enviado") {
        return None;
    }
    let dias = ultimo.fecha.dias_hasta(hoy);
    if dias < dias_minimos {
        return None;
    }
    let nombre = primer_nombre(&cli.contacto);
    let pedidos = pedidos_de(c, &cli.id);
    let (por_que, siguiente) = match pedidos.last() {
        Some(p) if cli.etapa == Etapa::Ganado => (
            match cadencia(&pedidos) {
                Some(cada) => format!(
                    "Pedía cada {} y ya van {} desde su último pedido ({}).",
                    dias_texto(cada),
                    dias_texto(p.fecha.dias_hasta(hoy)),
                    dia_mes(p.fecha)
                ),
                None => format!("Su último pedido fue el {}.", dia_mes(p.fecha)),
            },
            format!(
                "Escribirle a {nombre} por {} con su pedido de siempre ({} kg de {}).",
                canal_texto(cli.canal_preferido),
                p.kilos,
                minuscula_inicial(&p.producto)
            ),
        ),
        _ => (
            format!(
                "Es una propuesta de {} que sigue sin respuesta{}.",
                pesos(cli.valor),
                if es_hotel(cli) {
                    ", y los hoteles nuevos son un objetivo del Plan 2026 que va en riesgo"
                } else {
                    ""
                }
            ),
            format!("Llamar a {nombre} esta semana y preguntar si pudo revisar la propuesta."),
        ),
    };
    Some(ClienteFrio {
        cliente: cli.clone(),
        dias_silencio: dias,
        ultima_senal: format!(
            "Nuestro último mensaje fue por {} el {}: {}.",
            canal_texto(ultimo.fuente),
            dia_mes(ultimo.fecha),
            ultimo.titulo
        ),
        por_que_importa: por_que,
        siguiente_paso: siguiente,
        borrador: borrador_seguimiento(c, cli, hoy),
    })
}

/// Días promedio entre pedidos (con al menos dos pedidos).
fn cadencia(pedidos: &[&Pedido]) -> Option<i64> {
    let intervalos: Vec<i64> = pedidos
        .windows(2)
        .map(|par| par[0].fecha.dias_hasta(par[1].fecha))
        .collect();
    let n = i64::try_from(intervalos.len()).ok()?;
    (n > 0).then(|| intervalos.iter().sum::<i64>() / n)
}

// ---------------------------------------------------------------------------------------------
// Preparar una visita

/// El brief de una visita. Lo que viene de la cartera de Finanzas depende de `reglas`: sin permiso
/// no hay facturas ni cobros, y con un resumen solo el total vencido.
pub fn preparar_visita(
    c: &Corpus,
    cliente_id: &str,
    hoy: Fecha,
    reglas: &[ReglaCompartir],
) -> Option<Brief> {
    let cli = cliente_por_id(c, cliente_id)?;
    let nivel = nivel_cartera(reglas);
    let hist = historial(c, &cli.id);
    let pedidos = pedidos_de(c, &cli.id);
    let vencidas = match nivel {
        Nivel::Nunca => Vec::new(),
        _ => facturas_vencidas(c, &cli.id, hoy),
    };
    let plazo = hist
        .iter()
        .rev()
        .find_map(|r| fecha_etiqueta(r, "plazo").map(|p| (*r, p)));
    let activo = cli.etapa != Etapa::Ganado;
    let subida = subida_de_precio(c).filter(|_| activo);

    let mut citas: Vec<Cita> = hist
        .iter()
        .rev()
        .take(3)
        .map(|r| cita(r, &r.titulo))
        .collect();
    if activo {
        citas.extend(lista_precios(c).map(|r| cita(r, "Precio de lista del café de origen")));
    }
    if let Some((d, _)) = subida {
        citas.extend(acta_de(c, d).map(|r| cita(r, &d.titulo)));
    }
    if !vencidas.is_empty() {
        citas.extend(cita_cartera(c, nivel, "Facturas abiertas del cliente"));
    }

    Some(Brief {
        cliente: cli.clone(),
        quien_decide: format!("{}, {}", cli.contacto, cli.contacto_rol),
        que_compran: que_compran(cli, &hist, &pedidos),
        ultimo_pedido: pedidos.last().map(|p| (*p).clone()),
        promesas: promesas(cli, &hist, &vencidas, nivel),
        problemas_abiertos: problemas_abiertos(&hist, plazo, &vencidas, nivel, subida, hoy),
        que_proponer: que_proponer(cli, plazo, &vencidas, nivel, pedidos.is_empty(), hoy),
        fuentes: citas_unicas(citas),
    })
}

fn que_compran(cli: &Cliente, hist: &[&Registro], pedidos: &[&Pedido]) -> Vec<String> {
    let productos: Vec<String> = sin_repetidos(
        hist.iter()
            .filter_map(|r| etiqueta(r, "producto"))
            .map(str::to_string)
            .collect(),
        Clone::clone,
    );
    let mut por_producto: Vec<(String, u32, usize)> = Vec::new();
    for p in pedidos {
        match por_producto.iter_mut().find(|(n, _, _)| *n == p.producto) {
            Some(entrada) => {
                entrada.1 += p.kilos;
                entrada.2 += 1;
            }
            None => por_producto.push((p.producto.clone(), p.kilos, 1)),
        }
    }
    let compras = por_producto
        .into_iter()
        .map(|(n, kilos, veces)| format!("{n}: {kilos} kg en {veces} pedidos"));
    let todo: Vec<String> = productos.into_iter().chain(compras).collect();
    if todo.is_empty() {
        vec![format!(
            "Todavía no compran: oportunidad de {} en etapa {}",
            pesos(cli.valor),
            etapa_texto(cli.etapa)
        )]
    } else {
        todo
    }
}

fn promesas(cli: &Cliente, hist: &[&Registro], vencidas: &[&Factura], nivel: Nivel) -> Vec<String> {
    let nuestras = sin_repetidos(
        hist.iter()
            .filter_map(|r| etiqueta(r, "promesa"))
            .map(str::to_string)
            .collect(),
        Clone::clone,
    );
    let precio = hist.iter().rev().find_map(|r| {
        let p: u64 = etiqueta(r, "precio_kilo")?.parse().ok()?;
        let entrega = etiqueta(r, "entrega")
            .map(|e| format!(" con entrega los {e}"))
            .unwrap_or_default();
        Some(format!(
            "Precio del kilo: {}{entrega} (llamada del {})",
            pesos(p),
            dia_mes(r.fecha)
        ))
    });
    let del_cliente = hist.iter().rev().find_map(|r| {
        let p = etiqueta(r, "promesa_pago")?;
        let cierre = match (nivel, vencidas.first()) {
            (Nivel::Completo, Some(f)) => format!(" y la {} sigue sin pagarse", f.id),
            (Nivel::SoloResumen, Some(_)) => " y sigue sin pagarse".to_string(),
            _ => String::new(),
        };
        Some(format!(
            "{} prometió pagar «{p}» el {}{cierre}",
            cli.contacto,
            dia_mes(r.fecha)
        ))
    });
    precio
        .into_iter()
        .chain(nuestras)
        .chain(del_cliente)
        .collect()
}

fn problemas_abiertos(
    hist: &[&Registro],
    plazo: Option<(&Registro, Fecha)>,
    vencidas: &[&Factura],
    nivel: Nivel,
    subida: Option<(&Decision, u8)>,
    hoy: Fecha,
) -> Vec<String> {
    let del_plazo = plazo.map(|(r, f)| {
        let falta = hoy.dias_hasta(f);
        if falta < 0 {
            return format!("El plazo del {} ya pasó", dia_mes(f));
        }
        let sujeto = etiqueta(r, "competencia")
            .map(|x| format!("Compara con {x} y decide"))
            .unwrap_or_else(|| "Decide".to_string());
        format!(
            "{sujeto} hasta el {} (faltan {})",
            dia_mes(f),
            dias_texto(falta)
        )
    });
    let de_cartera: Vec<String> = match nivel {
        Nivel::Completo => vencidas
            .iter()
            .map(|f| {
                format!(
                    "La {} lleva {} vencida ({})",
                    f.id,
                    dias_texto(dias_vencida(f, hoy)),
                    pesos(f.monto)
                )
            })
            .collect(),
        Nivel::SoloResumen if !vencidas.is_empty() => {
            vec![format!("Saldo vencido: {}", pesos(total(vencidas)))]
        }
        _ => Vec::new(),
    };
    let del_comite = subida.map(|(d, pct)| {
        format!(
            "El comité decidió subir {} el precio del café desde enero ({}): conviene cerrar antes de que suba",
            pct_texto(pct),
            dia_mes(d.fecha)
        )
    });
    let silencio = hist.last().and_then(|r| {
        let dias = r.fecha.dias_hasta(hoy);
        (tiene(r, "enviado") && dias >= 7).then(|| {
            format!(
                "Sin respuesta a nuestro último mensaje desde hace {}",
                dias_texto(dias)
            )
        })
    });
    del_plazo
        .into_iter()
        .chain(de_cartera)
        .chain(del_comite)
        .chain(silencio)
        .collect()
}

fn que_proponer(
    cli: &Cliente,
    plazo: Option<(&Registro, Fecha)>,
    vencidas: &[&Factura],
    nivel: Nivel,
    sin_pedidos: bool,
    hoy: Fecha,
) -> Vec<String> {
    match cli.etapa {
        Etapa::Ganado if !vencidas.is_empty() => {
            let que = match nivel {
                Nivel::Completo => nombres_facturas(vencidas),
                _ => "el saldo vencido".to_string(),
            };
            vec![format!("Cobrar {que} antes de hablar de descuentos")]
        }
        Etapa::Ganado if sin_pedidos => {
            vec!["Confirmar con Diego que el primer despacho salga a tiempo".to_string()]
        }
        Etapa::Ganado => {
            vec!["Confirmar el siguiente pedido y que el despacho salga a tiempo".to_string()]
        }
        Etapa::Contacto => {
            vec!["Enviar la propuesta con los precios de la Lista de precios 2026".to_string()]
        }
        _ => {
            let cierre = match plazo {
                Some((_, f)) if hoy.dias_hasta(f) >= 0 => format!(
                    "Cerrar antes del {} con precio fijo hasta marzo (sugerencia de Truffle)",
                    dia_mes(f)
                ),
                _ => "Llamar para resolver las dudas de la propuesta".to_string(),
            };
            let referencias = es_hotel(cli).then(|| {
                "Llevar la ficha técnica y dos referencias de hoteles que ya trabajan con nosotros"
                    .to_string()
            });
            std::iter::once(cierre).chain(referencias).collect()
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Descuento

pub fn evaluar_descuento(
    c: &Corpus,
    cliente_id: &str,
    pct: u8,
    hoy: Fecha,
    reglas: &[ReglaCompartir],
) -> Option<DecisionDescuento> {
    let cli = cliente_por_id(c, cliente_id)?;
    let nivel = nivel_para(reglas, Area::Finanzas, Area::Ventas, "cartera");
    let hist = historial(c, &cli.id);
    let abiertas = facturas_abiertas(c, &cli.id);
    let vencidas = facturas_vencidas(c, &cli.id, hoy);
    let recomendado = match (nivel, vencidas.is_empty()) {
        (Nivel::Nunca, _) => 0,
        (_, true) => pct.min(DESCUENTO_TOPE),
        (_, false) => pct.min(DESCUENTO_CON_DEUDA),
    };

    let mut razones = razones_cartera(nivel, cli, &abiertas, &vencidas, hoy);
    if nivel != Nivel::Nunca && !vencidas.is_empty() {
        razones.extend(hist.iter().rev().find_map(|r| {
            let p = etiqueta(r, "promesa_pago")?;
            Some(format!(
                "{} escribió el {} que pagaban «{p}» y no pagó.",
                cli.contacto,
                dia_mes(r.fecha)
            ))
        }));
    }
    let subida = subida_de_precio(c);
    razones.extend(subida.map(|(d, n)| razon_subida(pct, n, d)));
    razones.push(razon_precio(pct, precio_lista(c), nivel));

    let (veredicto, condicion) = veredicto_y_condicion(cli, nivel, pct, recomendado, &vencidas);
    let borrador = borrador_descuento(c, cli, &hist, nivel, pct, recomendado, &vencidas);
    let pidio = hist
        .iter()
        .rev()
        .find(|r| etiqueta(r, "pide_descuento").is_some());
    let mut citas: Vec<Cita> = Vec::new();
    citas.extend(pidio.map(|r| cita(r, "Pidió descuento en el próximo pedido")));
    citas.extend(lista_precios(c).map(|r| cita(r, "Precio de lista del café de origen")));
    citas.extend(
        subida.and_then(|(d, _)| {
            acta_de(c, d).map(|r| cita(r, "Decisión de subir el precio en enero"))
        }),
    );
    if nivel != Nivel::Nunca {
        citas.extend(hoja_cartera(c).map(|r| cita(r, "Facturas abiertas del cliente")));
        citas.extend(
            hist.iter()
                .rev()
                .find(|r| etiqueta(r, "promesa_pago").is_some())
                .map(|r| cita(r, "Promesa de pago")),
        );
    }
    Some(DecisionDescuento {
        cliente: cli.clone(),
        pedido_pct: pct,
        recomendado_pct: recomendado,
        veredicto,
        razones,
        condicion,
        borrador: Some(borrador),
        fuentes: citas_unicas(citas),
    })
}

fn razones_cartera(
    nivel: Nivel,
    cli: &Cliente,
    abiertas: &[&Factura],
    vencidas: &[&Factura],
    hoy: Fecha,
) -> Vec<String> {
    match nivel {
        Nivel::Nunca => vec![format!(
            "Finanzas no comparte la cartera con Ventas, así que no puedo ver si {} está al día.",
            cli.nombre
        )],
        Nivel::SoloResumen if vencidas.is_empty() => {
            vec!["Finanzas comparte solo un resumen: no hay saldo vencido.".to_string()]
        }
        Nivel::SoloResumen => {
            let atraso = vencidas
                .iter()
                .map(|f| dias_vencida(f, hoy))
                .max()
                .unwrap_or(0);
            vec![format!(
                "Finanzas comparte solo un resumen: hay {} vencida por {}, con hasta {} de atraso.",
                cantidad_facturas(vencidas.len()),
                pesos(total(vencidas)),
                dias_texto(atraso)
            )]
        }
        Nivel::Completo if abiertas.is_empty() => {
            vec![format!(
                "{} está al día: no tiene facturas abiertas.",
                cli.nombre
            )]
        }
        Nivel::Completo => {
            let resumen = format!(
                "Debe {} en {}.",
                pesos(total(abiertas)),
                cantidad_facturas(abiertas.len())
            );
            let vencidas_txt = vencidas.iter().map(|f| {
                format!(
                    "La {} lleva {} vencida ({}).",
                    f.id,
                    dias_texto(dias_vencida(f, hoy)),
                    pesos(f.monto)
                )
            });
            let por_vencer = abiertas
                .iter()
                .filter(|f| dias_vencida(f, hoy) <= 0)
                .map(|f| {
                    format!(
                        "La {} por {} vence el {}.",
                        f.id,
                        pesos(f.monto),
                        dia_mes(f.vence)
                    )
                });
            std::iter::once(resumen)
                .chain(vencidas_txt)
                .chain(por_vencer)
                .collect()
        }
    }
}

fn razon_subida(pct: u8, subida: u8, d: &Decision) -> String {
    let minuto = d
        .minuto
        .map(|m| format!(", minuto {m}"))
        .unwrap_or_default();
    let efecto = if pct >= subida {
        "borra por completo"
    } else {
        "se come parte de"
    };
    format!(
        "Un {} {efecto} la subida de {} que el comité aprobó para enero ({}{minuto}).",
        pct_texto(pct),
        pct_texto(subida),
        dia_mes(d.fecha)
    )
}

fn razon_precio(pct: u8, lista: Option<u64>, nivel: Nivel) -> String {
    match (lista, nivel) {
        (Some(p), Nivel::Completo | Nivel::SoloResumen) => format!(
            "Con {} el kilo baja de {} a {}.",
            pct_texto(pct),
            pesos(p),
            pesos(p * u64::from(100 - pct.min(100)) / 100)
        ),
        _ => format!(
            "El {} se aplica sobre el precio de la Lista de precios 2026.",
            pct_texto(pct)
        ),
    }
}

fn veredicto_y_condicion(
    cli: &Cliente,
    nivel: Nivel,
    pct: u8,
    recomendado: u8,
    vencidas: &[&Factura],
) -> (String, Option<String>) {
    if nivel == Nivel::Nunca {
        return (
            "No puedo recomendar un descuento todavía: falta ver la cartera.".to_string(),
            Some(format!(
                "Que Martín confirme en finanzas que {} está al día.",
                cli.nombre
            )),
        );
    }
    if vencidas.is_empty() {
        let v = if recomendado >= pct {
            format!("Sí, puedes dar {}.", pct_texto(pct))
        } else {
            format!(
                "Da {}, que es el tope para un cliente al día.",
                pct_texto(recomendado)
            )
        };
        return (v, None);
    }
    let (que_pague, condicion) = if nivel == Nivel::Completo {
        let n = nombres_facturas(vencidas);
        (
            format!("si paga {n} esta semana"),
            format!("Que pague {n} esta semana, antes de aplicar el descuento."),
        )
    } else {
        (
            "si se pone al día esta semana".to_string(),
            "Que se ponga al día con lo vencido esta semana, antes de aplicar el descuento."
                .to_string(),
        )
    };
    let veredicto = if recomendado < pct {
        format!(
            "No des {} ahora. Ofrece {} en el próximo pedido {que_pague}.",
            pct_texto(pct),
            pct_texto(recomendado)
        )
    } else {
        format!(
            "Puedes dar {} en el próximo pedido, {que_pague}.",
            pct_texto(recomendado)
        )
    };
    (veredicto, Some(condicion))
}

fn borrador_descuento(
    c: &Corpus,
    cli: &Cliente,
    hist: &[&Registro],
    nivel: Nivel,
    pct: u8,
    recomendado: u8,
    vencidas: &[&Factura],
) -> Accion {
    let nombre = primer_nombre(&cli.contacto);
    let mut citas: Vec<Cita> = voz(c)
        .map(|v| cita(v, "Tu forma de escribir"))
        .into_iter()
        .collect();
    citas.extend(
        hist.iter()
            .rev()
            .find(|r| etiqueta(r, "pide_descuento").is_some())
            .map(|r| cita(r, "Pidió descuento en el próximo pedido")),
    );
    if nivel == Nivel::Nunca {
        let base = accion(
            format!("acc-pedir-cartera-{}", cli.id),
            TipoAccion::PedirAprobacion,
            "Truffle",
            "Martín (finanzas)".to_string(),
            format!("¿{} está al día?", cli.nombre),
            format!(
                "Martín, {} pide {} de descuento en su próximo pedido y Ventas no ve la cartera. ¿Me confirmas si está al día antes de responderle? Gracias, Sofía",
                cli.nombre,
                pct_texto(pct)
            ),
            citas,
        );
        return Accion {
            requiere_si_de: Some("martin".to_string()),
            ..base
        };
    }
    let cuerpo = if vencidas.is_empty() {
        format!(
            "Hola {nombre}, listo: para tu próximo pedido te damos {} de descuento. {FIRMA}",
            pct_texto(recomendado)
        )
    } else {
        let condicion = if nivel == Nivel::Completo {
            format!("{} queda pagada", nombres_facturas(vencidas))
        } else {
            "lo vencido queda pagado".to_string()
        };
        format!(
            "Hola {nombre}, gracias por escribirnos. Para tu próximo pedido podemos darte {} de descuento si {condicion} esta semana. ¿Te parece? {FIRMA}",
            pct_texto(recomendado)
        )
    };
    accion(
        format!("acc-descuento-{}", cli.id),
        tipo_por_canal(cli.canal_preferido),
        "Truffle",
        cli.contacto.clone(),
        format!("Descuento del próximo pedido de {}", cli.nombre),
        cuerpo,
        citas,
    )
}

// ---------------------------------------------------------------------------------------------
// Pregúntale

struct Consulta<'a> {
    texto: &'a str,
    /// Cuánto de la cartera de Finanzas puede leer Ventas.
    cartera: Nivel,
    norm: String,
    tokens: Vec<String>,
    cliente: Option<&'a Cliente>,
}

impl Consulta<'_> {
    /// Un patrón es una palabra exacta, "prefijo*" o una frase con espacios.
    fn dice(&self, patrones: &[&str]) -> bool {
        let relleno = format!(" {} ", self.norm);
        patrones.iter().any(|p| match p.strip_suffix('*') {
            Some(prefijo) => self.tokens.iter().any(|t| t.starts_with(prefijo)),
            None if p.contains(' ') => relleno.contains(&format!(" {p} ")),
            None => self.tokens.iter().any(|t| t == p),
        })
    }

    fn respuesta(&self, titulo: &str, cuerpo: String) -> Respuesta {
        Respuesta {
            pregunta: self.texto.to_string(),
            titulo: titulo.to_string(),
            cuerpo,
            items: Vec::new(),
            fuentes: Vec::new(),
            acciones: Vec::new(),
            sabe: true,
            derivar_a: None,
        }
    }
}

type Intencion = fn(&Corpus, &Consulta, Fecha) -> Option<Respuesta>;

/// En orden: la primera que reconoce la pregunta la responde.
const INTENCIONES: [Intencion; 9] = [
    intencion_lista_precios,
    intencion_entregas,
    intencion_manual,
    intencion_arriendo,
    intencion_sin_respuesta,
    intencion_decisiones,
    intencion_deuda,
    intencion_precio_cafe,
    intencion_estado,
];

/// Responde una pregunta con lo que hay en el cerebro. Las respuestas que se apoyan en la cartera de
/// Finanzas dependen de `reglas`: sin permiso se explica y se deriva, con un resumen solo hay el
/// total vencido.
pub fn preguntar(c: &Corpus, texto: &str, hoy: Fecha, reglas: &[ReglaCompartir]) -> Respuesta {
    let norm = normalizar(texto);
    let consulta = Consulta {
        texto,
        cartera: nivel_cartera(reglas),
        tokens: norm.split_whitespace().map(str::to_string).collect(),
        cliente: detectar_cliente(c, &norm),
        norm,
    };
    INTENCIONES
        .iter()
        .find_map(|intencion| intencion(c, &consulta, hoy))
        .unwrap_or_else(|| Respuesta {
            titulo: "No lo encuentro".to_string(),
            cuerpo: TEXTO_NO_SE.to_string(),
            sabe: false,
            derivar_a: Some(DERIVAR_A.to_string()),
            ..consulta.respuesta("", String::new())
        })
}

pub fn preguntas_sugeridas() -> Vec<String> {
    [
        "¿Cuánto nos debe Café Altura?",
        "¿Qué decidimos sobre el precio del café?",
        "¿Cómo va Hotel Casa Verde?",
        "¿Cuál es el precio del dólar mañana?",
        "¿Qué clientes no han respondido?",
        "¿Dónde está la lista de precios?",
        "¿Quién lleva las entregas?",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect()
}

fn detectar_cliente<'a>(c: &'a Corpus, norm: &str) -> Option<&'a Cliente> {
    let relleno = format!(" {norm} ");
    c.clientes.iter().find(|cli| {
        let completo = normalizar(&cli.nombre);
        let sin_generica = completo
            .split_once(' ')
            .filter(|(primera, _)| GENERICAS.contains(primera))
            .map(|(_, resto)| resto.to_string());
        [
            Some(completo),
            sin_generica,
            Some(normalizar(&cli.contacto)),
        ]
        .into_iter()
        .flatten()
        .any(|alias| !alias.is_empty() && relleno.contains(&format!(" {alias} ")))
    })
}

fn intencion_lista_precios(c: &Corpus, q: &Consulta, _hoy: Fecha) -> Option<Respuesta> {
    if !(q.dice(&["lista", "listas"]) && q.dice(&["precio*"])) {
        return None;
    }
    let r = lista_precios(c)?;
    let doc = c
        .documentos
        .iter()
        .find(|d| normalizar(&d.nombre).contains("lista de precios"))?;
    let actualizada = doc
        .actualizado
        .map(|f| {
            format!(
                " Se actualizó el {} y la cuida {}.",
                dia_mes(f),
                doc.honguito
            )
        })
        .unwrap_or_default();
    let precio_hoy = precio_lista(c)
        .map(|p| format!(" Hoy el café de origen sale a {} el kilo.", pesos(p)))
        .unwrap_or_default();
    Some(Respuesta {
        fuentes: vec![cita(r, "Lista de precios vigente")],
        ..q.respuesta(
            &doc.nombre,
            format!(
                "La {} está en {}.{actualizada}{precio_hoy}",
                doc.nombre, r.ubicacion
            ),
        )
    })
}

fn intencion_entregas(c: &Corpus, q: &Consulta, _hoy: Fecha) -> Option<Respuesta> {
    let de_entregas = q.dice(&["entrega*", "despacho*", "reparto*"]);
    let de_quien = q.dice(&[
        "quien",
        "quienes",
        "lleva",
        "llevan",
        "encargado",
        "responsable",
    ]);
    if !(de_entregas && de_quien) {
        return None;
    }
    let persona = c.personas.iter().find(|p| p.area == Area::Operaciones)?;
    let mut avisos: Vec<&Registro> = c
        .registros
        .iter()
        .filter(|r| r.fuente == Fuente::Slack && tiene(r, "tema:entregas"))
        .collect();
    avisos.sort_by_key(|r| std::cmp::Reverse(r.fecha));
    let canal = avisos
        .first()?
        .ubicacion
        .split(',')
        .next()
        .unwrap_or("Slack");
    Some(Respuesta {
        items: avisos
            .iter()
            .map(|r| format!("{}: {}", r.ubicacion, r.cuerpo))
            .collect(),
        fuentes: avisos.iter().take(2).map(|r| cita(r, &r.titulo)).collect(),
        ..q.respuesta(
            "Entregas",
            format!(
                "{} lleva las entregas ({}). Las coordina en {canal} con {}.",
                persona.nombre,
                persona.rol,
                honguito_de(persona.area)
            ),
        )
    })
}

fn intencion_manual(c: &Corpus, q: &Consulta, _hoy: Fecha) -> Option<Respuesta> {
    let (marca, titulo) = if q.dice(&["vacacion*"]) {
        ("vacaciones", "Vacaciones")
    } else if q.dice(&["prima", "primas"]) {
        ("prima", "Prima de diciembre")
    } else {
        return None;
    };
    let manual = c.registros.iter().find(|r| tiene(r, marca))?;
    let mut fuentes = vec![cita(manual, "Manual del colaborador 2026")];
    if marca == "prima" {
        fuentes.extend(
            c.registros
                .iter()
                .find(|r| {
                    r.fuente == Fuente::Gmail
                        && r.area == Area::Finanzas
                        && tiene(r, "tema:personas")
                })
                .map(|r| cita(r, "Aviso de finanzas al equipo")),
        );
    }
    Some(Respuesta {
        fuentes,
        ..q.respuesta(titulo, manual.cuerpo.clone())
    })
}

fn intencion_arriendo(c: &Corpus, q: &Consulta, hoy: Fecha) -> Option<Respuesta> {
    if !q.dice(&["arriendo", "contrato*", "renueva", "renovar", "renovacion"]) {
        return None;
    }
    let r = c
        .registros
        .iter()
        .find(|r| fecha_etiqueta(r, "vence").is_some())?;
    let vence = fecha_etiqueta(r, "vence")?;
    Some(Respuesta {
        fuentes: vec![cita(r, "Contrato con fecha de renovación")],
        ..q.respuesta(
            &r.titulo,
            format!(
                "El {} se renueva solo el {}, en {}. {} sugiere negociar el incremento antes.",
                minuscula_inicial(&r.titulo),
                dia_mes(vence),
                dias_texto(hoy.dias_hasta(vence)),
                honguito_de(r.area)
            ),
        )
    })
}

fn intencion_sin_respuesta(c: &Corpus, q: &Consulta, hoy: Fecha) -> Option<Respuesta> {
    let patrones = [
        "no han respondido",
        "sin respuesta",
        "no responden",
        "no contestan",
        "en silencio",
        "enfria*",
        "frios",
    ];
    if !q.dice(&patrones) {
        return None;
    }
    let frios = clientes_frios(c, hoy, DIAS_FRIO);
    if frios.is_empty() {
        return Some(q.respuesta(
            "Clientes sin respuesta",
            format!("Nadie lleva {} sin responder.", dias_texto(DIAS_FRIO)),
        ));
    }
    let ultimos: Vec<(&ClienteFrio, &Registro)> = frios
        .iter()
        .filter_map(|f| historial(c, &f.cliente.id).last().map(|r| (f, *r)))
        .collect();
    Some(Respuesta {
        items: ultimos
            .iter()
            .map(|(f, r)| {
                format!(
                    "{}: {} sin respuesta (por {}, {})",
                    f.cliente.nombre,
                    dias_texto(f.dias_silencio),
                    canal_texto(r.fuente),
                    dia_mes(r.fecha)
                )
            })
            .collect(),
        fuentes: ultimos.iter().map(|(_, r)| cita(r, &r.titulo)).collect(),
        acciones: frios.iter().map(|f| f.borrador.clone()).collect(),
        ..q.respuesta(
            "Clientes sin respuesta",
            format!(
                "{} no han respondido a nuestro último mensaje en {} o más. Truffle dejó un borrador para cada uno.",
                cantidad_clientes(frios.len()),
                dias_texto(DIAS_FRIO)
            ),
        )
    })
}

fn intencion_decisiones(c: &Corpus, q: &Consulta, _hoy: Fecha) -> Option<Respuesta> {
    if !q.dice(&["decid*", "decision*", "acordamos", "comite"]) {
        return None;
    }
    const RELLENO: [&str; 9] = [
        "decidimos",
        "decision",
        "decisiones",
        "comite",
        "acordamos",
        "cuales",
        "fueron",
        "sobre",
        "tomamos",
    ];
    let tema: Vec<&String> = q
        .tokens
        .iter()
        .filter(|t| t.len() >= 5 && !RELLENO.contains(&t.as_str()))
        .collect();
    let mut elegidas: Vec<&Decision> = c
        .decisiones
        .iter()
        .filter(|d| {
            let titulo = normalizar(&d.titulo);
            tema.is_empty() || tema.iter().any(|t| titulo.contains(t.as_str()))
        })
        .collect();
    elegidas.sort_by_key(|d| std::cmp::Reverse(d.fecha));
    if elegidas.is_empty() {
        return None;
    }
    let items: Vec<String> = elegidas
        .iter()
        .map(|d| {
            let minuto = d
                .minuto
                .map(|m| format!(", minuto {m}"))
                .unwrap_or_default();
            format!("{} ({}, {}{minuto})", d.titulo, d.origen, dia_mes(d.fecha))
        })
        .collect();
    let cuerpo = match elegidas.as_slice() {
        [d] => format!(
            "El {} del {} decidió: {}.",
            minuscula_inicial(&d.origen),
            dia_mes(d.fecha),
            minuscula_inicial(&d.titulo)
        ),
        varias => format!("Encontré {} decisiones.", varias.len()),
    };
    Some(Respuesta {
        items,
        fuentes: elegidas
            .iter()
            .filter_map(|d| acta_de(c, d).map(|r| cita(r, &d.titulo)))
            .collect(),
        ..q.respuesta("Decisiones del comité", cuerpo)
    })
}

fn intencion_deuda(c: &Corpus, q: &Consulta, hoy: Fecha) -> Option<Respuesta> {
    let palabras_deuda = q.dice(&[
        "debe", "deben", "deuda*", "adeuda*", "saldo*", "cartera", "cobrar", "vencid*",
    ]);
    match q.cliente {
        Some(cli) if palabras_deuda || q.dice(&["factura*"]) => {
            Some(respuesta_deuda(c, q, cli, hoy))
        }
        None if palabras_deuda => respuesta_cartera_general(c, q, hoy),
        _ => None,
    }
}

/// Lo que se responde de la cartera cuando Finanzas todavía no la comparte.
fn respuesta_sin_cartera(q: &Consulta, titulo: &str) -> Respuesta {
    Respuesta {
        derivar_a: Some(DERIVAR_CARTERA.to_string()),
        ..q.respuesta(titulo, TEXTO_SIN_CARTERA.to_string())
    }
}

fn respuesta_deuda(c: &Corpus, q: &Consulta, cli: &Cliente, hoy: Fecha) -> Respuesta {
    match q.cartera {
        Nivel::Nunca => respuesta_sin_cartera(q, &cli.nombre),
        Nivel::SoloResumen => resumen_deuda(c, q, cli, hoy),
        Nivel::Completo => detalle_deuda(c, q, cli, hoy),
    }
}

/// Con un resumen de la cartera solo se sabe el total vencido.
fn resumen_deuda(c: &Corpus, q: &Consulta, cli: &Cliente, hoy: Fecha) -> Respuesta {
    let vencidas = facturas_vencidas(c, &cli.id, hoy);
    let cuerpo = if vencidas.is_empty() {
        format!(
            "Finanzas comparte solo un resumen: {} no tiene saldo vencido.",
            cli.nombre
        )
    } else {
        format!(
            "Finanzas comparte solo un resumen: {} tiene {} vencidos.",
            cli.nombre,
            pesos(total(&vencidas))
        )
    };
    Respuesta {
        fuentes: cita_cartera(c, q.cartera, "").into_iter().collect(),
        ..q.respuesta(&cli.nombre, cuerpo)
    }
}

fn detalle_deuda(c: &Corpus, q: &Consulta, cli: &Cliente, hoy: Fecha) -> Respuesta {
    let abiertas = facturas_abiertas(c, &cli.id);
    let mut fuentes: Vec<Cita> = hoja_cartera(c)
        .map(|r| cita(r, "Hoja de cartera"))
        .into_iter()
        .collect();
    if abiertas.is_empty() {
        return Respuesta {
            fuentes,
            ..q.respuesta(
                &cli.nombre,
                format!("{} no tiene facturas abiertas.", cli.nombre),
            )
        };
    }
    let promesa = historial(c, &cli.id)
        .into_iter()
        .rev()
        .find_map(|r| etiqueta(r, "promesa_pago").map(|p| (r, p)));
    let frase_promesa = promesa
        .map(|(r, p)| {
            format!(
                " {} escribió el {} que pagaban «{p}».",
                cli.contacto,
                dia_mes(r.fecha)
            )
        })
        .unwrap_or_default();
    fuentes.extend(promesa.map(|(r, _)| cita(r, "Promesa de pago")));
    let items = abiertas
        .iter()
        .map(|f| {
            let d = dias_vencida(f, hoy);
            let estado = if d > 0 {
                format!("venció el {}, hace {}", dia_mes(f.vence), dias_texto(d))
            } else {
                format!("vence el {}", dia_mes(f.vence))
            };
            format!("{}: {}, {estado}", f.id, pesos(f.monto))
        })
        .collect();
    Respuesta {
        items,
        fuentes,
        ..q.respuesta(
            &cli.nombre,
            format!(
                "{} debe {} en {}. {}{frase_promesa}",
                cli.nombre,
                pesos(total(&abiertas)),
                cantidad_facturas(abiertas.len()),
                frase_facturas(&abiertas, hoy)
            ),
        )
    }
}

fn respuesta_cartera_general(c: &Corpus, q: &Consulta, hoy: Fecha) -> Option<Respuesta> {
    if q.cartera == Nivel::Nunca {
        return Some(respuesta_sin_cartera(q, "Cartera"));
    }
    let deudores: Vec<(&Cliente, Vec<&Factura>)> = c
        .clientes
        .iter()
        .map(|cli| (cli, facturas_abiertas(c, &cli.id)))
        .filter(|(_, fs)| !fs.is_empty())
        .collect();
    let hoja = hoja_cartera(c)?;
    let todas: Vec<&Factura> = deudores
        .iter()
        .flat_map(|(_, fs)| fs.iter().copied())
        .collect();
    let vencidas: Vec<&Factura> = todas
        .iter()
        .copied()
        .filter(|f| dias_vencida(f, hoy) > 0)
        .collect();
    if q.cartera == Nivel::SoloResumen {
        return Some(Respuesta {
            fuentes: cita_cartera(c, q.cartera, "").into_iter().collect(),
            ..q.respuesta(
                "Cartera",
                format!(
                    "Finanzas comparte solo un resumen: hay {} vencidos.",
                    pesos(total(&vencidas))
                ),
            )
        });
    }
    Some(Respuesta {
        items: deudores
            .iter()
            .map(|(cli, fs)| {
                format!(
                    "{}: {} en {}",
                    cli.nombre,
                    pesos(total(fs)),
                    cantidad_facturas(fs.len())
                )
            })
            .collect(),
        fuentes: vec![cita(hoja, "Hoja de cartera")],
        ..q.respuesta(
            "Cartera",
            format!(
                "Hay {} abiertas por {}, de las cuales {} están vencidas.",
                cantidad_facturas(todas.len()),
                pesos(total(&todas)),
                vencidas.len()
            ),
        )
    })
}

fn intencion_precio_cafe(c: &Corpus, q: &Consulta, _hoy: Fecha) -> Option<Respuesta> {
    if !(q.dice(&["precio*", "cuesta", "cuanto vale"]) && q.dice(&["cafe", "kilo"])) {
        return None;
    }
    let r = lista_precios(c)?;
    let p = precio_lista(c)?;
    let subida = subida_de_precio(c);
    let aviso = subida
        .map(|(_, pct)| {
            format!(
                " El comité decidió subirlo {} desde enero: quedaría en {}.",
                pct_texto(pct),
                pesos(p * u64::from(100 + u32::from(pct)) / 100)
            )
        })
        .unwrap_or_default();
    let mut fuentes = vec![cita(r, "Precio de lista del café de origen")];
    fuentes.extend(subida.and_then(|(d, _)| acta_de(c, d).map(|a| cita(a, &d.titulo))));
    Some(Respuesta {
        fuentes,
        ..q.respuesta(
            "Precio del café",
            format!(
                "El café de origen está a {} el kilo en la Lista de precios 2026.{aviso}",
                pesos(p)
            ),
        )
    })
}

fn intencion_estado(c: &Corpus, q: &Consulta, hoy: Fecha) -> Option<Respuesta> {
    let cli = q.cliente?;
    let hist = historial(c, &cli.id);
    let abiertas = facturas_abiertas(c, &cli.id);
    let plazo = hist
        .iter()
        .rev()
        .find_map(|r| fecha_etiqueta(r, "plazo").map(|p| (*r, p)))
        .filter(|(_, p)| hoy.dias_hasta(*p) >= 0)
        .map(|(r, p)| {
            let quien = etiqueta(r, "competencia")
                .map(|x| format!("Compara con {x} y decide"))
                .unwrap_or_else(|| "Decide".to_string());
            format!(
                "{quien} hasta el {} (faltan {})",
                dia_mes(p),
                dias_texto(hoy.dias_hasta(p))
            )
        });
    let ultimo = hist.last().map(|r| {
        format!(
            "Lo último: {} (hace {})",
            r.ubicacion,
            dias_texto(r.fecha.dias_hasta(hoy))
        )
    });
    let deuda = match q.cartera {
        Nivel::Nunca => None,
        Nivel::SoloResumen => {
            let vencidas = facturas_vencidas(c, &cli.id, hoy);
            (!vencidas.is_empty()).then(|| format!("Saldo vencido: {}", pesos(total(&vencidas))))
        }
        Nivel::Completo => (!abiertas.is_empty()).then(|| {
            format!(
                "Debe {}: {}",
                pesos(total(&abiertas)),
                frase_facturas(&abiertas, hoy)
            )
        }),
    };
    let items: Vec<String> =
        std::iter::once(format!("Contacto: {}, {}", cli.contacto, cli.contacto_rol))
            .chain(ultimo)
            .chain(plazo.clone())
            .chain(deuda)
            .collect();
    let mut fuentes: Vec<Cita> = hist
        .iter()
        .rev()
        .take(2)
        .map(|r| cita(r, &r.titulo))
        .collect();
    if !abiertas.is_empty() {
        fuentes.extend(cita_cartera(c, q.cartera, "Hoja de cartera"));
    }
    let frase_plazo = plazo.map(|p| format!(" {p}.")).unwrap_or_default();
    // El valor de pipeline no es cartera: se muestra igual con cualquier nivel de permiso.
    let oportunidad = format!(" con una oportunidad de {}", pesos(cli.valor));
    Some(Respuesta {
        items,
        fuentes,
        ..q.respuesta(
            &cli.nombre,
            format!(
                "{} está en {}{oportunidad}.{frase_plazo}",
                cli.nombre,
                etapa_texto(cli.etapa)
            ),
        )
    })
}

// ---------------------------------------------------------------------------------------------
// Mapa y Bandeja

pub fn mapa(c: &Corpus) -> Mapa {
    let conectadas: Vec<Fuente> = FUENTES_DEL_MAPA
        .iter()
        .copied()
        .filter(|f| *f != Fuente::Zoom)
        .collect();
    mapa_parcial(c, &conectadas)
}

pub fn mapa_parcial(c: &Corpus, fuentes_conectadas: &[Fuente]) -> Mapa {
    let activos: Vec<&Registro> = c
        .registros
        .iter()
        .filter(|r| fuentes_conectadas.contains(&r.fuente))
        .collect();
    let fuentes: Vec<Fuente> = FUENTES_DEL_MAPA
        .iter()
        .copied()
        .filter(|f| fuentes_conectadas.contains(f))
        .collect();
    let temas: Vec<String> = sin_repetidos(
        activos.iter().flat_map(|r| temas_de(r)).collect(),
        Clone::clone,
    );

    let nodos_fuente = fuentes.iter().map(|f| NodoMapa {
        id: format!("fuente:{}", slug_fuente(*f)),
        etiqueta: nombre_fuente(*f).to_string(),
        nodo: Nodo::Fuente(*f),
        peso: buscar(&EN_VENTAS, *f),
    });
    let nodos_persona = c.personas.iter().filter_map(|p| {
        let n = activos.iter().filter(|r| r.autor_id == p.id).count();
        (n > 0).then(|| NodoMapa {
            id: format!("persona:{}", p.id),
            etiqueta: p.nombre.clone(),
            nodo: Nodo::Persona(p.id.clone()),
            peso: cuenta(n),
        })
    });
    let nodos_cliente = c.clientes.iter().filter_map(|cli| {
        let n = activos
            .iter()
            .filter(|r| r.cliente_id.as_deref() == Some(cli.id.as_str()))
            .count();
        (n > 0).then(|| NodoMapa {
            id: format!("cliente:{}", cli.id),
            etiqueta: cli.nombre.clone(),
            nodo: Nodo::Cliente(cli.id.clone()),
            peso: cuenta(n),
        })
    });
    let nodos_tema = temas.iter().map(|t| NodoMapa {
        id: format!("tema:{t}"),
        etiqueta: nombre_tema(t),
        nodo: Nodo::Tema(t.clone()),
        peso: cuenta(activos.iter().filter(|r| temas_de(r).contains(t)).count()),
    });

    let mut hilos: Vec<Hilo> = Vec::new();
    for (de, a) in activos.iter().flat_map(|r| hilos_de(c, r)) {
        match hilos.iter_mut().find(|h| h.de == de && h.a == a) {
            Some(h) => h.peso += 1,
            None => hilos.push(Hilo { de, a, peso: 1 }),
        }
    }

    Mapa {
        nodos: nodos_fuente
            .chain(nodos_persona)
            .chain(nodos_cliente)
            .chain(nodos_tema)
            .collect(),
        hilos,
        conteos: fuentes.iter().map(|f| (*f, buscar(&CONTEOS, *f))).collect(),
        donde_vive: DONDE_VIVE
            .iter()
            .filter(|(_, _, requeridas)| requeridas.iter().any(|f| fuentes_conectadas.contains(f)))
            .map(|(tema, donde, _)| (tema.to_string(), donde.to_string()))
            .collect(),
    }
}

fn buscar(tabla: &[(Fuente, u32)], f: Fuente) -> u32 {
    tabla.iter().find(|(x, _)| *x == f).map_or(0, |(_, n)| *n)
}

fn cuenta(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

fn temas_de(r: &Registro) -> Vec<String> {
    r.etiquetas
        .iter()
        .filter_map(|e| e.strip_prefix("tema:").map(str::to_string))
        .collect()
}

/// Hilos (de, a) de un registro: fuente a autor, fuente a cliente y quién habla de qué tema.
fn hilos_de(c: &Corpus, r: &Registro) -> Vec<(String, String)> {
    let fuente = format!("fuente:{}", slug_fuente(r.fuente));
    let autor = c
        .personas
        .iter()
        .any(|p| p.id == r.autor_id)
        .then(|| format!("persona:{}", r.autor_id));
    let cliente = r.cliente_id.as_ref().map(|id| format!("cliente:{id}"));
    let quien = cliente.clone().or_else(|| autor.clone());
    let a_autor = autor.map(|a| (fuente.clone(), a));
    let a_cliente = cliente.map(|cl| (fuente.clone(), cl));
    let a_temas = quien.into_iter().flat_map(|q| {
        temas_de(r)
            .into_iter()
            .map(move |t| (q.clone(), format!("tema:{t}")))
    });
    a_autor
        .into_iter()
        .chain(a_cliente)
        .chain(a_temas)
        .collect()
}

/// Lo que espera el sí de Sofía en su Home: borradores de Truffle y pedidos a otras áreas.
/// Los que tocan la cartera de Finanzas dependen de `reglas`.
pub fn bandeja(c: &Corpus, hoy: Fecha, reglas: &[ReglaCompartir]) -> Vec<Accion> {
    let nivel = nivel_cartera(reglas);
    let de_hallazgos = hallazgos_primer_dia(c, hoy, reglas)
        .into_iter()
        .filter_map(|h| h.accion);
    let pedidos = c
        .clientes
        .iter()
        .filter_map(|cli| pedido_a_martin(c, cli, hoy, nivel));
    let de_frios = clientes_frios(c, hoy, DIAS_FRIO)
        .into_iter()
        .map(|f| f.borrador);
    sin_repetidos(de_hallazgos.chain(pedidos).chain(de_frios).collect(), |a| {
        a.id.clone()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::corpus::andina;
    use crate::fecha::HOY;
    use crate::model::{Area, Cita, EstadoRegla, Etapa, Nivel, Registro, TipoAccion};

    const RAYA: char = '\u{2014}';
    const SIN_RESPUESTA: &str = "No encuentro eso en el cerebro de Andina Alimentos, así que no te voy a inventar una respuesta. Busqué en 12.480 correos, 1.204 archivos y 186 reuniones.";

    fn regla_cartera(nivel: Nivel) -> Vec<ReglaCompartir> {
        vec![ReglaCompartir {
            id: "fin-ventas-cartera".to_string(),
            de: Area::Finanzas,
            a: Area::Ventas,
            dato: "cartera".to_string(),
            nivel,
            dueno_id: "martin".to_string(),
            estado: EstadoRegla::Aprobada,
            por_que: "prueba".to_string(),
            revisa: "Amanita".to_string(),
        }]
    }

    // Las pruebas de abajo describen el comportamiento con la cartera completa; las de otros niveles
    // viven en `cartera_por_nivel`.
    fn preguntar(c: &Corpus, texto: &str, hoy: Fecha) -> Respuesta {
        super::preguntar(c, texto, hoy, &regla_cartera(Nivel::Completo))
    }
    fn bandeja(c: &Corpus, hoy: Fecha) -> Vec<Accion> {
        super::bandeja(c, hoy, &regla_cartera(Nivel::Completo))
    }
    fn preparar_visita(c: &Corpus, id: &str, hoy: Fecha) -> Option<Brief> {
        super::preparar_visita(c, id, hoy, &regla_cartera(Nivel::Completo))
    }
    fn hallazgos_primer_dia(c: &Corpus, hoy: Fecha) -> Vec<Hallazgo> {
        super::hallazgos_primer_dia(c, hoy, &regla_cartera(Nivel::Completo))
    }
    fn clientes_enfriandose(c: &Corpus, hoy: Fecha, dias_minimos: i64) -> Vec<ClienteFrio> {
        super::clientes_enfriandose(c, hoy, dias_minimos, &regla_cartera(Nivel::Completo))
    }

    fn ids(frios: &[ClienteFrio]) -> Vec<&str> {
        frios.iter().map(|f| f.cliente.id.as_str()).collect()
    }

    fn citas_de_todo(c: &Corpus) -> Vec<Cita> {
        let mut todas = Vec::new();
        for h in hallazgos_primer_dia(c, HOY) {
            todas.extend(h.fuentes);
            todas.extend(h.accion.into_iter().flat_map(|a| a.fuentes));
        }
        for f in clientes_enfriandose(c, HOY, 7) {
            todas.extend(f.borrador.fuentes);
        }
        for cli in &c.clientes {
            if let Some(b) = preparar_visita(c, &cli.id, HOY) {
                todas.extend(b.fuentes);
            }
            for nivel in [Nivel::Completo, Nivel::SoloResumen, Nivel::Nunca] {
                if let Some(d) = evaluar_descuento(c, &cli.id, 8, HOY, &regla_cartera(nivel)) {
                    todas.extend(d.fuentes);
                    todas.extend(d.borrador.into_iter().flat_map(|a| a.fuentes));
                }
            }
        }
        for p in preguntas_sugeridas() {
            let r = preguntar(c, &p, HOY);
            todas.extend(r.fuentes);
            todas.extend(r.acciones.into_iter().flat_map(|a| a.fuentes));
        }
        for a in bandeja(c, HOY) {
            todas.extend(a.fuentes);
        }
        todas
    }

    // Casos de uso 1: clientes que se enfrian

    #[test]
    fn dos_semanas_da_mirador_y_la_espiga_y_no_casa_verde() {
        let c = andina();
        let frios = clientes_enfriandose(&c, HOY, 14);
        assert_eq!(ids(&frios), vec!["mirador-andino", "la-espiga"]);
        assert_eq!(frios[0].dias_silencio, 19);
        assert_eq!(frios[1].dias_silencio, 17);
        assert!(!ids(&frios).contains(&"casa-verde"));
    }

    #[test]
    fn una_semana_incluye_las_de_dos_semanas_y_solo_las_que_llegan_al_umbral() {
        let c = andina();
        let dos = clientes_enfriandose(&c, HOY, 14);
        let una = clientes_enfriandose(&c, HOY, 7);
        for f in &dos {
            assert!(ids(&una).contains(&f.cliente.id.as_str()));
        }
        assert!(una.iter().all(|f| f.dias_silencio >= 7));
        // Con el material real nadie mas llega a 7 dias (La Ceiba 4, Trigo Fino 3).
        assert_eq!(una.len(), 2);
        let tres = clientes_enfriandose(&c, HOY, 3);
        assert!(ids(&tres).contains(&"la-ceiba"));
        assert!(ids(&tres).contains(&"trigo-fino"));
        assert!(
            !ids(&tres).contains(&"cafe-altura"),
            "Café Altura nos escribió el último"
        );
        assert!(!ids(&tres).contains(&"casa-verde"));
    }

    #[test]
    fn cada_cliente_frio_trae_borrador_senal_y_motivo_calculados() {
        let c = andina();
        let frios = clientes_enfriandose(&c, HOY, 14);
        for f in &frios {
            assert!(!f.ultima_senal.is_empty());
            assert!(!f.por_que_importa.is_empty());
            assert!(!f.siguiente_paso.is_empty());
            assert!(!f.borrador.cuerpo.is_empty());
            assert!(!f.borrador.fuentes.is_empty());
            assert_eq!(f.borrador.agente, "Truffle");
        }
        assert_eq!(frios[0].borrador.tipo, TipoAccion::BorradorCorreo);
        assert_eq!(frios[1].borrador.tipo, TipoAccion::BorradorWhatsApp);
        assert!(frios[0].borrador.cuerpo.contains("19 días"));
        assert!(
            frios[1].por_que_importa.contains("14 días"),
            "pedía cada 14 días"
        );
        assert!(frios[1].borrador.cuerpo.contains("28 de octubre"));
    }

    #[test]
    fn los_dias_de_silencio_salen_de_la_fecha_de_hoy() {
        let c = andina();
        let manana = Fecha::new(2026, 11, 24);
        let frios = clientes_enfriandose(&c, manana, 14);
        assert_eq!(frios[0].dias_silencio, 20);
        assert_eq!(frios[1].dias_silencio, 18);
    }

    #[test]
    fn si_el_cliente_responde_deja_de_estar_frio() {
        let mut c = andina();
        c.registros.push(Registro {
            id: "r-prueba-respuesta".to_string(),
            fuente: Fuente::Gmail,
            area: Area::Ventas,
            fecha: Fecha::new(2026, 11, 20),
            autor_id: "mirador-andino".to_string(),
            cliente_id: Some("mirador-andino".to_string()),
            titulo: "Re: propuesta".to_string(),
            cuerpo: "La revisamos esta semana.".to_string(),
            ubicacion: "Correo de prueba, 20 de noviembre".to_string(),
            etiquetas: vec!["recibido".to_string()],
        });
        let frios = clientes_enfriandose(&c, HOY, 14);
        assert_eq!(ids(&frios), vec!["la-espiga"]);
    }

    // Primer dia

    #[test]
    fn los_hallazgos_son_tres_con_fuentes_y_accion() {
        let c = andina();
        let hs = hallazgos_primer_dia(&c, HOY);
        let clientes: Vec<_> = hs.iter().map(|h| h.cliente_id.as_deref()).collect();
        assert_eq!(
            clientes,
            vec![Some("casa-verde"), Some("cafe-altura"), Some("la-ceiba")]
        );
        for h in &hs {
            assert!(!h.fuentes.is_empty(), "{} sin fuentes", h.id);
            assert!(h.accion.is_some(), "{} sin accion", h.id);
            assert!(!h.detalle.is_empty() && !h.titulo.is_empty());
        }
        assert!(hs[0].detalle.contains("4 de diciembre"));
        assert!(hs[0].detalle.contains("$46.000"));
        assert!(hs[1].titulo.contains("$18.400.000"));
        assert!(hs[1].detalle.contains("13 días"));
        assert!(hs[2].detalle.contains("19 de noviembre"));
    }

    #[test]
    fn el_hallazgo_cambia_si_cambian_los_datos() {
        let mut c = andina();
        for f in &mut c.facturas {
            if f.id == "FAC-1019" {
                f.pagada = true;
            }
        }
        let hs = hallazgos_primer_dia(&c, HOY);
        assert!(
            hs.iter()
                .all(|h| h.cliente_id.as_deref() != Some("cafe-altura"))
        );
    }

    // Preparar visita

    #[test]
    fn la_visita_a_casa_verde_trae_el_plazo_del_4_de_diciembre() {
        let c = andina();
        let b = preparar_visita(&c, "casa-verde", HOY).expect("brief de casa verde");
        assert_eq!(b.cliente.nombre, "Hotel Casa Verde");
        assert!(b.quien_decide.contains("Paula Ríos"));
        assert!(
            b.problemas_abiertos
                .iter()
                .any(|p| p.contains("4 de diciembre"))
        );
        assert!(b.problemas_abiertos.iter().any(|p| p.contains("11 días")));
        assert!(
            b.problemas_abiertos.iter().any(|p| p.contains("6\u{a0}%")),
            "decision del comité"
        );
        assert!(
            b.promesas
                .iter()
                .any(|p| p.contains("$46.000") && p.contains("martes"))
        );
        assert!(
            b.que_proponer
                .iter()
                .any(|p| p.contains("precio fijo hasta marzo"))
        );
        assert!(b.que_proponer.iter().any(|p| p.contains("ficha técnica")));
        assert!(b.ultimo_pedido.is_none());
        assert!(!b.que_compran.is_empty());
        let ubicaciones: Vec<&str> = b.fuentes.iter().map(|f| f.ubicacion.as_str()).collect();
        assert!(ubicaciones.contains(&"Llamada con Paula, 23 de noviembre (minuto 14)"));
        assert!(ubicaciones.contains(&"Drive > Ventas > Lista de precios 2026"));
    }

    #[test]
    fn la_visita_a_un_cliente_que_no_existe_es_none() {
        assert!(preparar_visita(&andina(), "nadie", HOY).is_none());
    }

    #[test]
    fn la_visita_a_cafe_altura_trae_ultimo_pedido_y_deuda() {
        let c = andina();
        let b = preparar_visita(&c, "cafe-altura", HOY).expect("brief");
        assert!(b.ultimo_pedido.is_some());
        assert!(b.problemas_abiertos.iter().any(|p| p.contains("FAC-1019")));
    }

    // Descuento

    #[test]
    fn descuento_8_a_cafe_altura_recomienda_5_si_paga_la_fac_1019() {
        let c = andina();
        let d = evaluar_descuento(&c, "cafe-altura", 8, HOY, &regla_cartera(Nivel::Completo))
            .expect("decision");
        assert_eq!(d.pedido_pct, 8);
        assert_eq!(d.recomendado_pct, 5);
        let cond = d.condicion.expect("condicion");
        assert!(cond.contains("FAC-1019"));
        assert!(!cond.contains("FAC-1032"), "la 1032 no esta vencida");
        let razones = d.razones.join(" | ");
        assert!(razones.contains("$18.400.000"));
        assert!(razones.contains("13 días"));
        assert!(razones.contains("6\u{a0}%"), "subida de enero: {razones}");
        let b = d.borrador.expect("borrador a Martín Rey");
        assert_eq!(b.tipo, TipoAccion::BorradorWhatsApp);
        assert!(b.para.contains("Martín Rey"));
        assert!(b.cuerpo.contains("5\u{a0}%") && b.cuerpo.contains("FAC-1019"));
        assert!(!d.fuentes.is_empty());
    }

    #[test]
    fn el_descuento_se_calcula_desde_las_facturas() {
        let mut c = andina();
        for f in &mut c.facturas {
            if f.id == "FAC-1019" {
                f.pagada = true;
            }
        }
        let d = evaluar_descuento(&c, "cafe-altura", 8, HOY, &regla_cartera(Nivel::Completo))
            .expect("decision");
        assert_eq!(
            d.recomendado_pct, 8,
            "sin deuda vencida se puede dar lo pedido"
        );
        assert!(d.condicion.is_none());
        let tarde = Fecha::new(2026, 11, 30);
        let d2 = evaluar_descuento(
            &andina(),
            "cafe-altura",
            8,
            tarde,
            &regla_cartera(Nivel::Completo),
        )
        .expect("decision");
        let cond = d2.condicion.expect("condicion");
        assert!(cond.contains("FAC-1019") && cond.contains("FAC-1032"));
    }

    #[test]
    fn con_cartera_en_nunca_no_aparece_ningun_monto() {
        let c = andina();
        let d = evaluar_descuento(&c, "cafe-altura", 8, HOY, &regla_cartera(Nivel::Nunca))
            .expect("decision");
        let todo = format!("{d:?}");
        for prohibido in [
            "18.400.000",
            "7.900.000",
            "10.500.000",
            "FAC-1019",
            "FAC-1032",
            "$",
        ] {
            assert!(!todo.contains(prohibido), "filtra {prohibido}: {todo}");
        }
        assert!(
            d.razones
                .iter()
                .any(|r| r.contains("no comparte la cartera"))
        );
        assert!(d.recomendado_pct < 8);
        let b = d.borrador.expect("pide el sí de Martín");
        assert_eq!(b.tipo, TipoAccion::PedirAprobacion);
        assert_eq!(b.requiere_si_de.as_deref(), Some("martin"));
    }

    #[test]
    fn sin_regla_aprobada_se_trata_como_nunca() {
        let c = andina();
        let d = evaluar_descuento(&c, "cafe-altura", 8, HOY, &[]).expect("decision");
        assert!(!format!("{d:?}").contains("18.400.000"));
    }

    #[test]
    fn con_solo_resumen_da_el_total_vencido_sin_facturas() {
        let c = andina();
        let d = evaluar_descuento(
            &c,
            "cafe-altura",
            8,
            HOY,
            &regla_cartera(Nivel::SoloResumen),
        )
        .expect("decision");
        let todo = format!("{d:?}");
        assert!(todo.contains("$7.900.000"));
        assert!(!todo.contains("FAC-1019") && !todo.contains("FAC-1032"));
        assert!(!todo.contains("$10.500.000") && !todo.contains("$18.400.000"));
        assert_eq!(d.recomendado_pct, 5);
    }

    #[test]
    fn descuento_a_cliente_inexistente_es_none() {
        assert!(evaluar_descuento(&andina(), "nadie", 8, HOY, &[]).is_none());
    }

    // Preguntale

    #[test]
    fn cuanto_nos_debe_cafe_altura_responde_con_dos_fuentes() {
        let c = andina();
        let r = preguntar(&c, "¿Cuánto nos debe Café Altura?", HOY);
        assert!(r.sabe);
        assert!(r.cuerpo.contains("$18.400.000"));
        assert!(
            r.cuerpo
                .contains("La FAC-1019 por $7.900.000 venció el 10 de noviembre")
        );
        assert!(
            r.cuerpo
                .contains("la FAC-1032 por $10.500.000 vence el 28 de noviembre")
        );
        assert!(r.cuerpo.contains("«la próxima semana»"));
        assert_eq!(r.fuentes.len(), 2);
        assert!(
            r.fuentes
                .iter()
                .any(|f| f.ubicacion.contains("Hoja de cartera"))
        );
        assert!(
            r.fuentes
                .iter()
                .any(|f| f.ubicacion == "Correo de Martín Rey, 12 de noviembre")
        );
        assert_eq!(r.derivar_a, None);
    }

    #[test]
    fn el_dolar_de_manana_no_se_sabe_y_se_deriva_a_morel() {
        let r = preguntar(&andina(), "¿Cuál es el precio del dólar mañana?", HOY);
        assert!(!r.sabe);
        assert_eq!(r.derivar_a.as_deref(), Some("Morel"));
        assert_eq!(r.cuerpo, SIN_RESPUESTA);
        assert!(r.fuentes.is_empty());
    }

    #[test]
    fn todas_las_sugeridas_responden_menos_la_del_dolar() {
        let c = andina();
        let sugeridas = preguntas_sugeridas();
        assert_eq!(sugeridas.len(), 7);
        for p in &sugeridas {
            let r = preguntar(&c, p, HOY);
            if p.contains("dólar") {
                assert!(!r.sabe, "{p}");
            } else {
                assert!(r.sabe, "{p}");
                assert!(!r.fuentes.is_empty(), "{p} sin fuentes");
                assert!(!r.cuerpo.is_empty(), "{p}");
            }
        }
    }

    #[test]
    fn decisiones_sobre_el_precio_del_cafe() {
        let r = preguntar(&andina(), "¿Qué decidimos sobre el precio del café?", HOY);
        assert!(r.sabe);
        assert!(
            r.items
                .iter()
                .any(|i| i.contains("Subir 6 % el precio del café desde enero"))
        );
        assert!(r.items.iter().all(|i| !i.contains("conductor")));
        assert!(
            r.fuentes
                .iter()
                .any(|f| f.ubicacion.contains("16 de noviembre"))
        );
    }

    #[test]
    fn como_va_casa_verde_cuenta_el_estado() {
        let r = preguntar(&andina(), "¿Cómo va Hotel Casa Verde?", HOY);
        assert!(r.sabe);
        assert!(r.cuerpo.contains("Negociación"));
        assert!(r.cuerpo.contains("$24.000.000"));
        assert!(r.cuerpo.contains("4 de diciembre"));
        assert!(!r.fuentes.is_empty());
    }

    #[test]
    fn quien_lleva_las_entregas_es_diego_en_bodega() {
        let r = preguntar(&andina(), "¿Quién lleva las entregas?", HOY);
        assert!(r.sabe);
        assert!(r.cuerpo.contains("Diego"));
        assert!(
            r.fuentes
                .iter()
                .any(|f| f.fuente == Fuente::Slack && f.ubicacion.contains("#bodega"))
        );
    }

    #[test]
    fn donde_esta_la_lista_de_precios() {
        let r = preguntar(&andina(), "¿Dónde está la lista de precios?", HOY);
        assert!(r.sabe);
        assert!(r.cuerpo.contains("Drive > Ventas > Lista de precios 2026"));
        assert!(r.cuerpo.contains("2 de noviembre"));
    }

    #[test]
    fn clientes_sin_respuesta_lista_los_frios_con_borradores() {
        let r = preguntar(&andina(), "¿Qué clientes no han respondido?", HOY);
        assert!(r.sabe);
        assert_eq!(r.items.len(), 2);
        assert!(r.items[0].contains("Hotel Mirador Andino") && r.items[0].contains("19 días"));
        assert_eq!(r.acciones.len(), 2);
    }

    #[test]
    fn vacaciones_y_prima_citan_el_manual() {
        let c = andina();
        let v = preguntar(&c, "¿Cómo pido vacaciones y cuántos días tengo?", HOY);
        assert!(v.sabe && v.cuerpo.contains("15 días hábiles"));
        assert!(
            v.fuentes
                .iter()
                .any(|f| f.ubicacion == "Manual del colaborador 2026, página 12")
        );
        let p = preguntar(&c, "¿Cuándo pagan la prima?", HOY);
        assert!(p.sabe && p.cuerpo.contains("20 de diciembre"));
        assert!(
            p.fuentes
                .iter()
                .any(|f| f.ubicacion == "Manual del colaborador 2026, página 21")
        );
    }

    #[test]
    fn el_arriendo_de_la_bodega_vence_en_22_dias() {
        let r = preguntar(
            &andina(),
            "¿Cuándo vence el contrato de arriendo de la bodega?",
            HOY,
        );
        assert!(r.sabe);
        assert!(r.cuerpo.contains("22 días") && r.cuerpo.contains("15 de diciembre"));
    }

    #[test]
    fn preguntar_ignora_tildes_mayusculas_y_signos() {
        let c = andina();
        let r = preguntar(&c, "cuanto nos debe CAFE ALTURA", HOY);
        assert!(r.sabe && r.cuerpo.contains("$18.400.000"));
        assert_eq!(r.pregunta, "cuanto nos debe CAFE ALTURA");
    }

    #[test]
    fn preguntar_con_texto_vacio_no_inventa() {
        let r = preguntar(&andina(), "   ", HOY);
        assert!(!r.sabe);
        assert_eq!(r.derivar_a.as_deref(), Some("Morel"));
    }

    #[test]
    fn martin_de_finanzas_y_martin_rey_no_se_confunden() {
        let r = preguntar(&andina(), "¿Cuánto nos debe Martín Rey?", HOY);
        assert!(r.sabe && r.cuerpo.contains("Café Altura"));
    }

    // Mapa y bandeja

    #[test]
    fn el_mapa_parcial_crece_con_mas_fuentes() {
        let c = andina();
        let uno = mapa_parcial(&c, &[Fuente::Gmail]);
        let dos = mapa_parcial(&c, &[Fuente::Gmail, Fuente::Drive]);
        let tres = mapa_parcial(&c, &[Fuente::Gmail, Fuente::Drive, Fuente::Slack]);
        let todo = mapa(&c);
        assert!(uno.nodos.len() < dos.nodos.len());
        assert!(dos.nodos.len() < tres.nodos.len());
        assert!(tres.nodos.len() < todo.nodos.len());
        assert!(uno.hilos.len() < dos.hilos.len());
        assert!(mapa_parcial(&c, &[]).nodos.is_empty());
        for f in [Fuente::WhatsApp, Fuente::Calendar, Fuente::Reunion] {
            let con = mapa_parcial(&c, &[Fuente::Gmail, f]);
            assert!(con.nodos.len() > uno.nodos.len(), "{f:?} no suma nodos");
        }
    }

    #[test]
    fn el_mapa_trae_conteos_reales_y_donde_vive_cada_cosa() {
        let c = andina();
        let m = mapa(&c);
        assert!(m.conteos.contains(&(Fuente::Gmail, 12_480)));
        assert!(m.conteos.contains(&(Fuente::Drive, 1_204)));
        assert!(m.conteos.contains(&(Fuente::Reunion, 186)));
        assert!(m.conteos.contains(&(Fuente::Slack, 3)));
        let donde: Vec<&str> = m.donde_vive.iter().map(|(t, _)| t.as_str()).collect();
        assert_eq!(
            donde,
            vec![
                "Precios",
                "Acuerdos con clientes",
                "Cartera",
                "Entregas",
                "Decisiones"
            ]
        );
        assert!(
            m.donde_vive[0]
                .1
                .contains("Drive > Ventas > Lista de precios 2026")
        );
        assert!(m.donde_vive[3].1.contains("#bodega"));
        let ids: Vec<&str> = m.nodos.iter().map(|n| n.id.as_str()).collect();
        for n in &m.nodos {
            assert_eq!(
                ids.iter().filter(|i| **i == n.id).count(),
                1,
                "id repetido {}",
                n.id
            );
        }
        for h in &m.hilos {
            assert!(
                ids.contains(&h.de.as_str()) && ids.contains(&h.a.as_str()),
                "hilo roto {h:?}"
            );
            assert!(h.peso > 0);
        }
        let parcial = mapa_parcial(&c, &[Fuente::Gmail]);
        assert_eq!(parcial.conteos.len(), 1);
        assert!(
            parcial
                .donde_vive
                .iter()
                .all(|(t, _)| t == "Acuerdos con clientes")
        );
    }

    #[test]
    fn la_bandeja_trae_el_borrador_a_casa_verde() {
        let c = andina();
        let b = bandeja(&c, HOY);
        assert!(b.len() >= 4);
        let cv = b
            .iter()
            .find(|a| a.para.contains("Paula Ríos"))
            .expect("borrador a Casa Verde");
        assert_eq!(cv.agente, "Truffle");
        assert_eq!(cv.asunto, "Precio por volumen para Casa Verde");
        assert!(cv.cuerpo.contains("$46.000") && cv.cuerpo.contains("los martes"));
        assert!(
            b.iter()
                .any(|a| a.requiere_si_de.as_deref() == Some("martin"))
        );
        let h = hallazgos_primer_dia(&c, HOY);
        let del_hallazgo = h[0].accion.as_ref().expect("accion");
        assert_eq!(
            del_hallazgo.id, cv.id,
            "mismo borrador en hallazgo y bandeja"
        );
    }

    // Integridad

    #[test]
    fn toda_cita_apunta_a_un_registro_del_corpus() {
        let c = andina();
        let citas = citas_de_todo(&c);
        assert!(citas.len() > 30);
        for cita in citas {
            let r = c
                .registros
                .iter()
                .find(|r| r.id == cita.registro_id)
                .unwrap_or_else(|| panic!("cita rota {cita:?}"));
            assert_eq!(r.ubicacion, cita.ubicacion);
            assert_eq!(r.fuente, cita.fuente);
        }
    }

    #[test]
    fn ninguna_salida_lleva_raya_larga() {
        let c = andina();
        let mut texto = format!(
            "{:?}{:?}",
            hallazgos_primer_dia(&c, HOY),
            clientes_enfriandose(&c, HOY, 7)
        );
        texto.push_str(&format!("{:?}{:?}", bandeja(&c, HOY), mapa(&c)));
        for cli in &c.clientes {
            texto.push_str(&format!("{:?}", preparar_visita(&c, &cli.id, HOY)));
            texto.push_str(&format!(
                "{:?}",
                evaluar_descuento(&c, &cli.id, 8, HOY, &regla_cartera(Nivel::Completo))
            ));
        }
        for p in preguntas_sugeridas() {
            texto.push_str(&format!("{:?}", preguntar(&c, &p, HOY)));
        }
        assert!(!texto.is_empty());
        assert!(!texto.contains(RAYA));
    }

    #[test]
    fn ningun_cliente_con_etapa_ganado_pasa_por_cliente_nuevo_sin_pedidos() {
        let c = andina();
        let brasa = preparar_visita(&c, "brasa", HOY).expect("brief");
        assert_eq!(brasa.cliente.etapa, Etapa::Ganado);
        assert!(brasa.ultimo_pedido.is_none());
    }
}

// ---------------------------------------------------------------------------------------------
// Cartera de Finanzas: lo que Ventas ve depende de las reglas de permisos (A13)

#[cfg(test)]
mod cartera_por_nivel {
    use super::*;
    use crate::corpus::andina;
    use crate::fecha::HOY;
    use crate::model::EstadoRegla;
    use crate::permisos::{aprobar, reglas_propuestas};

    const MONTOS: [&str; 3] = ["$18.400.000", "$7.900.000", "$10.500.000"];
    const PREGUNTAS: [&str; 9] = [
        "¿Cuánto nos debe Café Altura?",
        "¿Cuánto nos deben los clientes?",
        "¿Qué clientes tienen cartera vencida?",
        "cuánto debe Martín Rey",
        "¿Cómo va Café Altura?",
        "¿Cómo va Hotel Casa Verde?",
        "facturas de Café Altura",
        "¿Qué clientes no han respondido?",
        "¿Qué decidimos sobre el precio del café?",
    ];

    fn con_nivel(nivel: Nivel) -> Vec<ReglaCompartir> {
        vec![ReglaCompartir {
            id: "fin-ventas-cartera".to_string(),
            de: Area::Finanzas,
            a: Area::Ventas,
            dato: "Cartera por cliente".to_string(),
            nivel,
            dueno_id: "martin".to_string(),
            estado: EstadoRegla::Aprobada,
            por_que: "prueba".to_string(),
            revisa: "Amanita".to_string(),
        }]
    }

    fn v_preguntar(c: &Corpus, t: &str, reglas: &[ReglaCompartir]) -> Respuesta {
        preguntar(c, t, HOY, reglas)
    }
    fn v_bandeja(c: &Corpus, reglas: &[ReglaCompartir]) -> Vec<Accion> {
        bandeja(c, HOY, reglas)
    }
    fn v_visita(c: &Corpus, id: &str, reglas: &[ReglaCompartir]) -> Option<Brief> {
        preparar_visita(c, id, HOY, reglas)
    }
    fn v_hallazgos(c: &Corpus, reglas: &[ReglaCompartir]) -> Vec<Hallazgo> {
        hallazgos_primer_dia(c, HOY, reglas)
    }

    /// Todo lo que el motor le muestra a Ventas, en texto de depuracion para buscar fugas.
    fn salidas(c: &Corpus, reglas: &[ReglaCompartir]) -> Vec<String> {
        let mut v = vec![
            format!("{:?}", v_hallazgos(c, reglas)),
            format!("{:?}", clientes_enfriandose(c, HOY, 0, reglas)),
            format!("{:?}", v_bandeja(c, reglas)),
        ];
        for cli in &c.clientes {
            v.push(format!("{:?}", v_visita(c, &cli.id, reglas)));
        }
        for p in PREGUNTAS
            .iter()
            .copied()
            .chain(["¿Qué decidimos sobre el precio del café?"])
        {
            v.push(format!("{:?}", v_preguntar(c, p, reglas)));
        }
        for p in preguntas_sugeridas() {
            v.push(format!("{:?}", v_preguntar(c, &p, reglas)));
        }
        v
    }

    fn sin_cartera(texto: &str) -> bool {
        !texto.contains("FAC-")
            && !texto.contains("Hoja de cartera")
            && MONTOS.iter().all(|m| !texto.contains(m))
    }

    fn accion<'a>(acciones: &'a [Accion], id: &str) -> Option<&'a Accion> {
        acciones.iter().find(|a| a.id == id)
    }

    #[test]
    fn sin_reglas_o_en_nunca_nada_muestra_la_cartera() {
        let c = andina();
        let juegos: [Vec<ReglaCompartir>; 4] = [
            Vec::new(),
            reglas_propuestas(),
            con_nivel(Nivel::Nunca),
            vec![ReglaCompartir {
                estado: EstadoRegla::Rechazada,
                ..con_nivel(Nivel::Completo).remove(0)
            }],
        ];
        for reglas in &juegos {
            for texto in salidas(&c, reglas) {
                assert!(sin_cartera(&texto), "fuga de cartera: {texto}");
            }
        }
    }

    #[test]
    fn en_nunca_la_deuda_se_explica_y_se_deriva_sin_montos() {
        let c = andina();
        for reglas in [Vec::new(), con_nivel(Nivel::Nunca)] {
            for p in [
                "¿Cuánto nos debe Café Altura?",
                "¿Cuánto nos deben los clientes?",
            ] {
                let r = v_preguntar(&c, p, &reglas);
                assert_eq!(r.cuerpo, TEXTO_SIN_CARTERA, "{p}");
                assert!(r.items.is_empty() && r.fuentes.is_empty() && r.acciones.is_empty());
                assert_eq!(r.derivar_a.as_deref(), Some("Reishi"), "{p}");
            }
        }
    }

    #[test]
    fn en_nunca_la_bandeja_omite_el_recordatorio_y_el_pedido_no_lleva_factura() {
        let c = andina();
        for reglas in [Vec::new(), con_nivel(Nivel::Nunca)] {
            let b = v_bandeja(&c, &reglas);
            assert!(accion(&b, "acc-recordatorio-cafe-altura").is_none());
            let pedido =
                accion(&b, "acc-pedido-martin-cafe-altura").expect("el pedido a Martín sigue");
            assert_eq!(pedido.requiere_si_de.as_deref(), Some("martin"));
            let texto = format!("{} {}", pedido.asunto, pedido.cuerpo);
            for malo in ["FAC-", "días", "vencid", "$"] {
                assert!(!texto.contains(malo), "{malo} en {texto}");
            }
            assert!(
                texto.contains("Café Altura") && texto.contains("8\u{a0}%"),
                "{texto}"
            );
        }
    }

    #[test]
    fn en_nunca_la_visita_a_cafe_altura_no_menciona_facturas() {
        let c = andina();
        for reglas in [Vec::new(), con_nivel(Nivel::Nunca)] {
            let b = v_visita(&c, "cafe-altura", &reglas).expect("brief");
            let lineas: Vec<&String> = b
                .promesas
                .iter()
                .chain(&b.problemas_abiertos)
                .chain(&b.que_proponer)
                .collect();
            assert!(!lineas.is_empty());
            for l in lineas {
                assert!(
                    !l.contains("FAC-") && !l.contains("vencid") && !l.contains("Cobrar"),
                    "{l}"
                );
            }
            assert!(b.fuentes.iter().all(|f| !f.ubicacion.contains("Finanzas")));
        }
    }

    #[test]
    fn en_nunca_el_hallazgo_de_descuento_sigue_pero_sin_cartera() {
        let c = andina();
        let hs = v_hallazgos(&c, &con_nivel(Nivel::Nunca));
        assert_eq!(hs.len(), 3);
        let h = hs
            .iter()
            .find(|h| h.id == "h-descuento-cafe-altura")
            .expect("hallazgo");
        assert_eq!(h.detalle, TEXTO_SIN_CARTERA);
        assert!(
            h.titulo.contains("8\u{a0}%") && !h.titulo.contains("debe"),
            "{}",
            h.titulo
        );
        assert!(h.accion.is_none());
    }

    #[test]
    fn en_solo_resumen_aparece_solo_el_total_vencido() {
        let c = andina();
        let reglas = con_nivel(Nivel::SoloResumen);
        let prohibidos = [
            "FAC-",
            "$18.400.000",
            "$10.500.000",
            "13 días",
            "28 de noviembre",
        ];
        let r = v_preguntar(&c, "¿Cuánto nos debe Café Altura?", &reglas);
        let b = v_bandeja(&c, &reglas);
        let visita = v_visita(&c, "cafe-altura", &reglas).expect("brief");
        let hs = v_hallazgos(&c, &reglas);
        let general = v_preguntar(&c, "¿Cuánto nos deben los clientes?", &reglas);
        let estado = v_preguntar(&c, "¿Cómo va Café Altura?", &reglas);
        let trozos = [
            format!("{r:?}"),
            format!("{b:?}"),
            format!("{visita:?}"),
            format!("{hs:?}"),
            format!("{general:?}"),
            format!("{estado:?}"),
        ];
        for t in &trozos {
            for malo in prohibidos {
                assert!(!t.contains(malo), "{malo} en {t}");
            }
        }
        assert!(
            r.cuerpo.contains("$7.900.000") && r.items.is_empty(),
            "{}",
            r.cuerpo
        );
        assert!(general.cuerpo.contains("$7.900.000") && general.items.is_empty());
        assert!(estado.items.iter().any(|i| i.contains("$7.900.000")));
        let pedido = accion(&b, "acc-pedido-martin-cafe-altura").expect("pedido");
        assert!(pedido.cuerpo.contains("$7.900.000"), "{}", pedido.cuerpo);
        let recordatorio = accion(&b, "acc-recordatorio-cafe-altura").expect("recordatorio");
        assert!(recordatorio.cuerpo.contains("$7.900.000"));
        assert!(
            visita
                .problemas_abiertos
                .iter()
                .any(|l| l.contains("$7.900.000"))
        );
        assert!(hs.iter().any(|h| h.titulo.contains("$7.900.000")));
    }

    #[test]
    fn el_estado_de_un_cliente_no_trae_la_cartera_sin_permiso() {
        let c = andina();
        for reglas in [Vec::new(), con_nivel(Nivel::Nunca)] {
            let r = v_preguntar(&c, "¿Cómo va Café Altura?", &reglas);
            let texto = format!("{r:?}");
            assert!(sin_cartera(&texto), "{texto}");
            assert!(
                !texto.contains("Debe") && !texto.contains("Saldo vencido"),
                "{texto}"
            );
        }
        // El valor de pipeline no es cartera (el de Café Altura ya no coincide con su deuda):
        // la oportunidad se muestra siempre, con o sin permiso.
        let casa = v_preguntar(&c, "¿Cómo va Hotel Casa Verde?", &[]);
        assert!(casa.cuerpo.contains("oportunidad de"), "{}", casa.cuerpo);
        for reglas in [
            Vec::new(),
            reglas_propuestas(),
            con_nivel(Nivel::Nunca),
            con_nivel(Nivel::SoloResumen),
            con_nivel(Nivel::Completo),
        ] {
            let altura = v_preguntar(&c, "¿Cómo va Café Altura?", &reglas);
            assert!(
                altura.cuerpo.contains("con una oportunidad de $12.600.000"),
                "{}",
                altura.cuerpo
            );
        }
    }

    #[test]
    fn el_valor_de_pipeline_de_altura_no_coincide_con_su_deuda() {
        let c = andina();
        let altura = c
            .clientes
            .iter()
            .find(|x| x.id == "cafe-altura")
            .expect("Altura");
        assert_eq!(altura.valor, 12_600_000);
        assert!(MONTOS.iter().all(|m| !m.contains("12.600.000")));
    }

    #[test]
    fn los_textos_del_motor_escriben_el_porcentaje_con_espacio_duro() {
        // Citas literales de datos del corpus (título de la decisión, correo del cliente).
        const DEL_CORPUS: [&str; 4] = [
            "Subir 6 % el precio del café desde enero",
            "subir 6 % el precio del café desde enero",
            "Pide 8 % de descuento",
            "nos puedes dar 8 % de descuento",
        ];
        fn con_espacio_normal(texto: &str) -> bool {
            let chars: Vec<char> = texto.chars().collect();
            chars
                .windows(3)
                .any(|w| w[0].is_ascii_digit() && w[1] == ' ' && w[2] == '%')
        }
        let c = andina();
        let mut textos = Vec::new();
        for reglas in [
            Vec::new(),
            reglas_propuestas(),
            con_nivel(Nivel::Nunca),
            con_nivel(Nivel::SoloResumen),
            con_nivel(Nivel::Completo),
        ] {
            textos.extend(salidas(&c, &reglas));
            for cli in &c.clientes {
                for pct in [5, 8, 12] {
                    textos.push(format!(
                        "{:?}",
                        evaluar_descuento(&c, &cli.id, pct, HOY, &reglas)
                    ));
                }
            }
        }
        for mut t in textos {
            for lit in DEL_CORPUS {
                t = t.replace(lit, "");
            }
            assert!(
                !con_espacio_normal(&t),
                "porcentaje con espacio normal en {t}"
            );
        }
    }

    #[test]
    fn en_completo_todo_sigue_como_hoy() {
        let c = andina();
        let reglas = con_nivel(Nivel::Completo);
        let r = v_preguntar(&c, "¿Cuánto nos debe Café Altura?", &reglas);
        assert!(r.cuerpo.contains("$18.400.000") && r.cuerpo.contains("FAC-1019"));
        assert_eq!(r.items.len(), 2);
        assert!(r.fuentes.iter().any(|f| f.detalle == "Hoja de cartera"));
        let b = v_bandeja(&c, &reglas);
        let recordatorio = accion(&b, "acc-recordatorio-cafe-altura").expect("recordatorio");
        assert!(recordatorio.cuerpo.contains("FAC-1019"));
        let pedido = accion(&b, "acc-pedido-martin-cafe-altura").expect("pedido");
        assert!(
            pedido.cuerpo.contains("la FAC-1019 lleva 13 días vencida"),
            "{}",
            pedido.cuerpo
        );
        let visita = v_visita(&c, "cafe-altura", &reglas).expect("brief");
        assert!(
            visita
                .promesas
                .iter()
                .any(|p| p.contains("la FAC-1019 sigue sin pagarse"))
        );
        let hs = v_hallazgos(&c, &reglas);
        assert!(hs.iter().any(|h| h.titulo.contains("$18.400.000")));
    }

    #[test]
    fn al_aprobar_la_cartera_vuelve_el_detalle() {
        let c = andina();
        let antes = v_preguntar(&c, "¿Cuánto nos debe Café Altura?", &reglas_propuestas());
        assert_eq!(antes.cuerpo, TEXTO_SIN_CARTERA);
        let aprobadas = aprobar(&reglas_propuestas(), "fin-ventas-cartera");
        let despues = v_preguntar(&c, "¿Cuánto nos debe Café Altura?", &aprobadas);
        assert!(despues.cuerpo.contains("$18.400.000"));
    }
}
