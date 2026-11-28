//! Datos ficticios de Andina Alimentos (el mismo caso del material de Mycelium, con dos clientes nuestros).
//!
//! Convenciones de las etiquetas de un registro (las lee el motor, nada se parsea del cuerpo):
//! "enviado" (lo mandó alguien de Andina), "recibido" (lo mandó el cliente), "reunion" (llamada o reunión),
//! "tema:<x>", "plazo:AAAA-MM-DD", "kg_mes:N", "precio_kilo:N", "precio_lista:N", "entrega:<dia>",
//! "producto:<texto>", "promesa:<texto>", "promesa_pago:<texto>", "competencia:<texto>",
//! "pide_descuento:N", "correo:<direccion>", "vence:AAAA-MM-DD", "voz".

use crate::fecha::{Fecha, HOY};
use crate::model::{
    Area, Cliente, Corpus, Decision, Documento, Etapa, Factura, Fuente, Pedido, Persona, Registro,
    Tono,
};

const fn d(mes: u8, dia: u8) -> Fecha {
    Fecha::new(2026, mes, dia)
}

pub fn andina() -> Corpus {
    Corpus {
        empresa: "Andina Alimentos".to_string(),
        personas: personas(),
        clientes: clientes(),
        registros: registros(),
        facturas: facturas(),
        pedidos: pedidos(),
        decisiones: decisiones(),
        documentos: documentos(),
    }
}

fn persona(id: &str, nombre: &str, rol: &str, area: Area) -> Persona {
    Persona {
        id: id.to_string(),
        nombre: nombre.to_string(),
        rol: rol.to_string(),
        area,
    }
}

fn personas() -> Vec<Persona> {
    vec![
        persona("laura", "Laura", "Fundadora", Area::Direccion),
        persona("sofia", "Sofía", "Jefa de ventas", Area::Ventas),
        persona("martin", "Martín", "Finanzas", Area::Finanzas),
        persona("diego", "Diego", "Operaciones", Area::Operaciones),
    ]
}

/// Datos fijos de un cliente; lo demás (canal, etapa, valor, último contacto) va aparte.
struct Ficha<'a> {
    id: &'a str,
    nombre: &'a str,
    segmento: &'a str,
    contacto: &'a str,
    rol: &'a str,
    ciudad: &'a str,
}

fn cliente(
    f: Ficha,
    canal: Fuente,
    etapa: Etapa,
    valor: u64,
    ultimo_contacto: Fecha,
    nuestro: bool,
) -> Cliente {
    Cliente {
        id: f.id.to_string(),
        nombre: f.nombre.to_string(),
        segmento: f.segmento.to_string(),
        contacto: f.contacto.to_string(),
        contacto_rol: f.rol.to_string(),
        ciudad: f.ciudad.to_string(),
        canal_preferido: canal,
        etapa,
        valor,
        ultimo_contacto,
        nuestro,
    }
}

fn clientes() -> Vec<Cliente> {
    let ficha = |id, nombre, segmento, contacto, rol, ciudad| Ficha {
        id,
        nombre,
        segmento,
        contacto,
        rol,
        ciudad,
    };
    vec![
        cliente(
            ficha(
                "casa-verde",
                "Hotel Casa Verde",
                "Hotel",
                "Paula Ríos",
                "compras",
                "Cartagena",
            ),
            Fuente::Gmail,
            Etapa::Negociacion,
            24_000_000,
            d(11, 23),
            false,
        ),
        cliente(
            ficha(
                "cafe-altura",
                "Café Altura",
                "Cafetería",
                "Martín Rey",
                "gerente",
                "Bogotá",
            ),
            Fuente::WhatsApp,
            Etapa::Ganado,
            12_600_000,
            d(11, 20),
            false,
        ),
        cliente(
            ficha(
                "brasa",
                "Restaurante Brasa",
                "Restaurante",
                "Camila Ortega",
                "chef",
                "Medellín",
            ),
            Fuente::WhatsApp,
            Etapa::Ganado,
            15_200_000,
            d(11, 22),
            false,
        ),
        cliente(
            ficha(
                "mercado-el-sol",
                "Mercado El Sol",
                "Mercado",
                "Andrés Gil",
                "compras",
                "Cali",
            ),
            Fuente::Gmail,
            Etapa::Contacto,
            31_000_000,
            d(11, 17),
            false,
        ),
        cliente(
            ficha(
                "trigo-fino",
                "Panadería Trigo Fino",
                "Panadería",
                "Jorge Mesa",
                "dueño",
                "Bogotá",
            ),
            Fuente::Gmail,
            Etapa::Propuesta,
            9_500_000,
            d(11, 20),
            false,
        ),
        cliente(
            ficha(
                "la-ceiba",
                "Hostal La Ceiba",
                "Hostal",
                "Rosa Díaz",
                "administradora",
                "Santa Marta",
            ),
            Fuente::Gmail,
            Etapa::Propuesta,
            6_800_000,
            d(11, 19),
            false,
        ),
        cliente(
            ficha(
                "mirador-andino",
                "Hotel Mirador Andino",
                "Hotel",
                "Elena Prada",
                "gerente general",
                "Manizales",
            ),
            Fuente::Gmail,
            Etapa::Propuesta,
            14_000_000,
            d(11, 4),
            true,
        ),
        cliente(
            ficha(
                "la-espiga",
                "Panadería La Espiga",
                "Panadería",
                "Hernán Quiroga",
                "dueño",
                "Medellín",
            ),
            Fuente::WhatsApp,
            Etapa::Ganado,
            5_400_000,
            d(11, 6),
            true,
        ),
    ]
}

/// Un registro con todos sus campos con nombre, para que los datos se lean de un vistazo.
struct Msg<'a> {
    id: &'a str,
    fuente: Fuente,
    area: Area,
    fecha: Fecha,
    autor: &'a str,
    cliente: Option<&'a str>,
    titulo: &'a str,
    cuerpo: &'a str,
    ubicacion: &'a str,
    etiquetas: &'a [&'a str],
}

fn registro(m: Msg) -> Registro {
    Registro {
        id: m.id.to_string(),
        fuente: m.fuente,
        area: m.area,
        fecha: m.fecha,
        autor_id: m.autor.to_string(),
        cliente_id: m.cliente.map(str::to_string),
        titulo: m.titulo.to_string(),
        cuerpo: m.cuerpo.to_string(),
        ubicacion: m.ubicacion.to_string(),
        etiquetas: m.etiquetas.iter().map(|e| e.to_string()).collect(),
    }
}

fn registros() -> Vec<Registro> {
    [
        registros_casa_verde(),
        registros_cartera(),
        registros_otros_clientes(),
        registros_equipo(),
        registros_documentos(),
    ]
    .concat()
}

fn registros_casa_verde() -> Vec<Registro> {
    vec![
        registro(Msg {
            id: "r-cv-correo-18nov",
            fuente: Fuente::Gmail,
            area: Area::Ventas,
            fecha: d(11, 18),
            autor: "casa-verde",
            cliente: Some("casa-verde"),
            titulo: "Re: Café de origen para Hotel Casa Verde",
            cuerpo: "Hola Sofía, gracias por la información. Necesitamos precio por volumen para 120 kg al mes. Estamos comparando con nuestro proveedor actual y definimos hasta el 4 de diciembre. Paula Ríos, compras.",
            ubicacion: "Correo de Paula, 18 de noviembre",
            etiquetas: &[
                "recibido",
                "tema:acuerdos",
                "kg_mes:120",
                "plazo:2026-12-04",
                "competencia:su proveedor actual",
                "correo:compras@hotelcasaverde.co",
            ],
        }),
        registro(Msg {
            id: "r-cv-llamada-23nov",
            fuente: Fuente::Reunion,
            area: Area::Ventas,
            fecha: d(11, 23),
            autor: "sofia",
            cliente: Some("casa-verde"),
            titulo: "Llamada con Paula Ríos",
            cuerpo: "Minuto 14. Paula pide precio por volumen para 120 kg al mes de café de origen. Sofía responde con el kilo a $46.000 y entrega semanal los martes. Paula lo compara con su proveedor actual y decide hasta el 4 de diciembre.",
            ubicacion: "Llamada con Paula, 23 de noviembre (minuto 14)",
            etiquetas: &[
                "reunion",
                "tema:acuerdos",
                "kg_mes:120",
                "precio_kilo:46000",
                "entrega:martes",
                "plazo:2026-12-04",
                "competencia:su proveedor actual",
                "producto:Café de origen, 120 kg al mes",
                "promesa:Enviar la ficha técnica y dos referencias de hoteles",
            ],
        }),
        registro(Msg {
            id: "r-slack-ventas-09nov",
            fuente: Fuente::Slack,
            area: Area::Ventas,
            fecha: d(11, 9),
            autor: "laura",
            cliente: None,
            titulo: "Meta de 3 hoteles nuevos",
            cuerpo: "Sofía, Hotel Casa Verde y Hostal La Ceiba son los hoteles que más cerca están de cerrar. Con uno más llegamos a los 3 hoteles nuevos del Plan 2026.",
            ubicacion: "Slack > #ventas, 9 de noviembre",
            etiquetas: &["tema:acuerdos"],
        }),
    ]
}

fn registros_cartera() -> Vec<Registro> {
    vec![
        registro(Msg {
            id: "r-ca-correo-12nov",
            fuente: Fuente::Gmail,
            area: Area::Ventas,
            fecha: d(11, 12),
            autor: "cafe-altura",
            cliente: Some("cafe-altura"),
            titulo: "Re: Facturas pendientes",
            cuerpo: "Hola Sofía, estamos pendientes de las facturas. Pagamos la próxima semana, sin falta. Martín Rey, gerente.",
            ubicacion: "Correo de Martín Rey, 12 de noviembre",
            etiquetas: &[
                "recibido",
                "tema:cartera",
                "promesa_pago:la próxima semana",
                "correo:gerencia@cafealtura.co",
            ],
        }),
        registro(Msg {
            id: "r-ca-whatsapp-20nov",
            fuente: Fuente::WhatsApp,
            area: Area::Ventas,
            fecha: d(11, 20),
            autor: "cafe-altura",
            cliente: Some("cafe-altura"),
            titulo: "Pide 8 % de descuento",
            cuerpo: "Sofía, para el próximo pedido, ¿nos puedes dar 8 % de descuento? Seguimos creciendo con ustedes. Martín Rey.",
            ubicacion: "WhatsApp de Martín Rey, 20 de noviembre",
            etiquetas: &["recibido", "tema:precios", "pide_descuento:8"],
        }),
        registro(Msg {
            id: "r-hoja-cartera",
            fuente: Fuente::Drive,
            area: Area::Finanzas,
            fecha: HOY,
            autor: "martin",
            cliente: None,
            titulo: "Hoja de cartera",
            cuerpo: "Actualizada hoy a las 6:00. Café Altura: FAC-1019 por $7.900.000, vence el 10 de noviembre. FAC-1032 por $10.500.000, vence el 28 de noviembre. Total abierto de Café Altura: $18.400.000.",
            ubicacion: "Drive > Finanzas > Hoja de cartera",
            etiquetas: &["tema:cartera"],
        }),
    ]
}

fn registros_otros_clientes() -> Vec<Registro> {
    vec![
        registro(Msg {
            id: "r-brasa-whatsapp-22nov",
            fuente: Fuente::WhatsApp,
            area: Area::Ventas,
            fecha: d(11, 22),
            autor: "brasa",
            cliente: Some("brasa"),
            titulo: "Aceptan la propuesta",
            cuerpo: "Sofía, aceptamos la propuesta. Quedamos atentos al primer despacho. Camila Ortega.",
            ubicacion: "WhatsApp de Camila Ortega, 22 de noviembre",
            etiquetas: &["recibido", "tema:acuerdos"],
        }),
        registro(Msg {
            id: "r-sol-reunion-17nov",
            fuente: Fuente::Reunion,
            area: Area::Ventas,
            fecha: d(11, 17),
            autor: "sofia",
            cliente: Some("mercado-el-sol"),
            titulo: "Reunión con Andrés Gil",
            cuerpo: "Reunión de compras con Andrés Gil. Quieren conocer precios de café de origen y harinas. Falta enviar la propuesta.",
            ubicacion: "Reunión con Andrés Gil, 17 de noviembre (minuto 9)",
            etiquetas: &["reunion", "tema:acuerdos"],
        }),
        registro(Msg {
            id: "r-tf-correo-20nov",
            fuente: Fuente::Gmail,
            area: Area::Ventas,
            fecha: d(11, 20),
            autor: "sofia",
            cliente: Some("trigo-fino"),
            titulo: "Propuesta de harinas para Panadería Trigo Fino",
            cuerpo: "Hola Jorge, te comparto la propuesta de harinas para la panadería. Quedo atenta a tus comentarios. Sofía.",
            ubicacion: "Correo a Jorge Mesa, 20 de noviembre",
            etiquetas: &["enviado", "tema:acuerdos", "correo:jorge@trigofino.co"],
        }),
        registro(Msg {
            id: "r-lc-correo-19nov",
            fuente: Fuente::Gmail,
            area: Area::Ventas,
            fecha: d(11, 19),
            autor: "sofia",
            cliente: Some("la-ceiba"),
            titulo: "Propuesta de café de origen para Hostal La Ceiba",
            cuerpo: "Hola Rosa, te comparto la propuesta de café de origen para el hostal, con entrega semanal. Quedo atenta. Sofía.",
            ubicacion: "Correo a Rosa Díaz, 19 de noviembre",
            etiquetas: &[
                "enviado",
                "tema:acuerdos",
                "correo:administracion@hostallaceiba.co",
            ],
        }),
        registro(Msg {
            id: "r-ma-correo-04nov",
            fuente: Fuente::Gmail,
            area: Area::Ventas,
            fecha: d(11, 4),
            autor: "sofia",
            cliente: Some("mirador-andino"),
            titulo: "Propuesta de café de origen para Hotel Mirador Andino",
            cuerpo: "Hola Elena, te comparto la propuesta de café de origen para el hotel, con entrega semanal. Quedo atenta. Sofía.",
            ubicacion: "Correo a Elena Prada, 4 de noviembre",
            etiquetas: &[
                "enviado",
                "tema:acuerdos",
                "correo:gerencia@miradorandino.co",
            ],
        }),
        registro(Msg {
            id: "r-le-whatsapp-28oct",
            fuente: Fuente::WhatsApp,
            area: Area::Ventas,
            fecha: d(10, 28),
            autor: "la-espiga",
            cliente: Some("la-espiga"),
            titulo: "Repite el pedido de harina",
            cuerpo: "Sofía, repetimos el pedido de harina de trigo, 400 kg. Hernán.",
            ubicacion: "WhatsApp de Hernán Quiroga, 28 de octubre",
            etiquetas: &["recibido", "tema:acuerdos"],
        }),
        registro(Msg {
            id: "r-le-whatsapp-06nov",
            fuente: Fuente::WhatsApp,
            area: Area::Ventas,
            fecha: d(11, 6),
            autor: "sofia",
            cliente: Some("la-espiga"),
            titulo: "Seguimiento del pedido de harina",
            cuerpo: "Hola Hernán, ¿cómo vamos con la harina de esta quincena? Cuando quieras te dejo listo el pedido. Sofía.",
            ubicacion: "WhatsApp a Hernán Quiroga, 6 de noviembre",
            etiquetas: &["enviado", "tema:acuerdos"],
        }),
    ]
}

fn registros_equipo() -> Vec<Registro> {
    vec![
        registro(Msg {
            id: "r-bodega-20nov",
            fuente: Fuente::Slack,
            area: Area::Operaciones,
            fecha: d(11, 20),
            autor: "diego",
            cliente: None,
            titulo: "Despachos de la semana",
            cuerpo: "Despachos de los martes listos. La ruta del norte sigue sin conductor. Yo llevo las entregas desde la bodega.",
            ubicacion: "Slack > #bodega, 20 de noviembre",
            etiquetas: &["tema:entregas"],
        }),
        registro(Msg {
            id: "r-bodega-22nov",
            fuente: Fuente::Slack,
            area: Area::Operaciones,
            fecha: d(11, 22),
            autor: "diego",
            cliente: None,
            titulo: "Primer despacho de Restaurante Brasa",
            cuerpo: "Restaurante Brasa aceptó la propuesta. Programo su primer despacho esta semana y lo reviso yo.",
            ubicacion: "Slack > #bodega, 22 de noviembre",
            etiquetas: &["tema:entregas"],
        }),
        registro(Msg {
            id: "r-acta-16nov",
            fuente: Fuente::Reunion,
            area: Area::Direccion,
            fecha: d(11, 16),
            autor: "laura",
            cliente: None,
            titulo: "Acta del comité",
            cuerpo: "Reunión de 52 minutos. Decisiones: subir 6 % el precio del café desde enero (minuto 18). Contratar un conductor para las rutas del norte.",
            ubicacion: "Acta del comité, 16 de noviembre (minuto 18)",
            etiquetas: &["reunion", "tema:decisiones", "tema:precios"],
        }),
        registro(Msg {
            id: "r-acta-02nov",
            fuente: Fuente::Reunion,
            area: Area::Direccion,
            fecha: d(11, 2),
            autor: "laura",
            cliente: None,
            titulo: "Acta del comité",
            cuerpo: "Decisión: pagar a proveedores a 45 días.",
            ubicacion: "Acta del comité, 2 de noviembre",
            etiquetas: &["reunion", "tema:decisiones"],
        }),
        registro(Msg {
            id: "r-prima-02nov",
            fuente: Fuente::Gmail,
            area: Area::Finanzas,
            fecha: d(11, 2),
            autor: "martin",
            cliente: None,
            titulo: "La prima de diciembre",
            cuerpo: "Equipo, la prima de diciembre se paga a más tardar el 20 de diciembre, junto con la nómina de la segunda quincena. Martín.",
            ubicacion: "Correo de Martín al equipo, 2 de noviembre",
            etiquetas: &["tema:personas"],
        }),
        registro(Msg {
            id: "r-cal-comite-23nov",
            fuente: Fuente::Calendar,
            area: Area::Direccion,
            fecha: HOY,
            autor: "laura",
            cliente: None,
            titulo: "Comité semanal",
            cuerpo: "4:00 p. m. con Martín, Sofía y Diego. Agenda: cartera vencida, renovación de la bodega y objetivo de ventas de diciembre.",
            ubicacion: "Calendar > Comité semanal, 23 de noviembre",
            etiquetas: &["tema:decisiones"],
        }),
        registro(Msg {
            id: "r-voz-sofia",
            fuente: Fuente::Gmail,
            area: Area::Ventas,
            fecha: HOY,
            autor: "sofia",
            cliente: None,
            titulo: "Tu forma de escribir",
            cuerpo: "Mensajes cortos, saludo por el nombre, una sola pregunta al final y firma con un abrazo.",
            ubicacion: "Tu forma de escribir, aprendida de 340 correos tuyos",
            etiquetas: &["voz"],
        }),
    ]
}

fn registros_documentos() -> Vec<Registro> {
    vec![
        registro(Msg {
            id: "r-doc-lista-precios",
            fuente: Fuente::Drive,
            area: Area::Ventas,
            fecha: d(11, 2),
            autor: "sofia",
            cliente: None,
            titulo: "Lista de precios 2026",
            cuerpo: "Café de origen: precio de lista $46.000 el kilo. Entrega los martes. Actualizada el 2 de noviembre.",
            ubicacion: "Drive > Ventas > Lista de precios 2026",
            etiquetas: &["tema:precios", "precio_lista:46000", "entrega:martes"],
        }),
        registro(Msg {
            id: "r-doc-manual-p12",
            fuente: Fuente::Drive,
            area: Area::Personas,
            fecha: d(1, 15),
            autor: "laura",
            cliente: None,
            titulo: "Manual del colaborador 2026: vacaciones",
            cuerpo: "Tienes 15 días hábiles al año. Se piden en el formulario de Personas con dos semanas de anticipación, y tu líder las aprueba.",
            ubicacion: "Manual del colaborador 2026, página 12",
            etiquetas: &["tema:personas", "vacaciones"],
        }),
        registro(Msg {
            id: "r-doc-manual-p21",
            fuente: Fuente::Drive,
            area: Area::Personas,
            fecha: d(1, 15),
            autor: "laura",
            cliente: None,
            titulo: "Manual del colaborador 2026: prima",
            cuerpo: "La prima de diciembre se paga a más tardar el 20 de diciembre, junto con la nómina de la segunda quincena.",
            ubicacion: "Manual del colaborador 2026, página 21",
            etiquetas: &["tema:personas", "prima"],
        }),
        registro(Msg {
            id: "r-doc-arriendo",
            fuente: Fuente::Drive,
            area: Area::Legal,
            fecha: d(1, 10),
            autor: "laura",
            cliente: None,
            titulo: "Contrato de arriendo bodega calle 13",
            cuerpo: "El contrato se renueva solo el 15 de diciembre.",
            ubicacion: "Drive > Legal > Contrato de arriendo bodega calle 13",
            etiquetas: &["tema:contratos", "vence:2026-12-15"],
        }),
    ]
}

fn factura(id: &str, monto: u64, emitida: Fecha, vence: Fecha) -> Factura {
    Factura {
        id: id.to_string(),
        cliente_id: "cafe-altura".to_string(),
        monto,
        emitida,
        vence,
        pagada: false,
    }
}

fn facturas() -> Vec<Factura> {
    vec![
        factura("FAC-1019", 7_900_000, d(10, 26), d(11, 10)),
        factura("FAC-1032", 10_500_000, d(11, 13), d(11, 28)),
    ]
}

fn pedido(
    id: &str,
    cliente: &str,
    fecha: Fecha,
    producto: &str,
    kilos: u32,
    precio: u64,
) -> Pedido {
    Pedido {
        id: id.to_string(),
        cliente_id: cliente.to_string(),
        fecha,
        producto: producto.to_string(),
        kilos,
        precio_kilo: precio,
    }
}

fn pedidos() -> Vec<Pedido> {
    let cafe = "Café de origen";
    let harina = "Harina de trigo";
    vec![
        pedido("ped-ca-1", "cafe-altura", d(10, 24), cafe, 170, 46_000),
        pedido("ped-ca-2", "cafe-altura", d(11, 12), cafe, 230, 46_000),
        pedido("ped-le-1", "la-espiga", d(9, 30), harina, 350, 3_200),
        pedido("ped-le-2", "la-espiga", d(10, 14), harina, 380, 3_200),
        pedido("ped-le-3", "la-espiga", d(10, 28), harina, 400, 3_200),
    ]
}

fn decision(id: &str, titulo: &str, fecha: Fecha, minuto: Option<u16>, area: Area) -> Decision {
    Decision {
        id: id.to_string(),
        titulo: titulo.to_string(),
        fecha,
        origen: "Comité semanal".to_string(),
        minuto,
        area,
    }
}

fn decisiones() -> Vec<Decision> {
    vec![
        decision(
            "dec-precio-enero",
            "Subir 6 % el precio del café desde enero",
            d(11, 16),
            Some(18),
            Area::Direccion,
        ),
        decision(
            "dec-conductor",
            "Contratar un conductor para las rutas del norte",
            d(11, 16),
            None,
            Area::Operaciones,
        ),
        decision(
            "dec-proveedores",
            "Pagar a proveedores a 45 días",
            d(11, 2),
            None,
            Area::Finanzas,
        ),
    ]
}

fn documento(
    nombre: &str,
    ruta: &str,
    estado: String,
    tono: Tono,
    actualizado: Option<Fecha>,
    honguito: &str,
) -> Documento {
    Documento {
        id: format!("doc-{}", nombre.to_lowercase().replace(' ', "-")),
        nombre: nombre.to_string(),
        ruta: ruta.to_string(),
        estado,
        tono,
        actualizado,
        honguito: honguito.to_string(),
    }
}

fn documentos() -> Vec<Documento> {
    let dias_arriendo = HOY.dias_hasta(d(12, 15));
    vec![
        documento(
            "Lista de precios 2026",
            "Drive > Ventas",
            "Al día".to_string(),
            Tono::Bien,
            Some(d(11, 2)),
            "Truffle",
        ),
        documento(
            "Hoja de cartera",
            "Drive > Finanzas",
            "Cartera vencida $38.000.000".to_string(),
            Tono::Atencion,
            Some(HOY),
            "Reishi",
        ),
        documento(
            "Manual del colaborador 2026",
            "Drive > Personas",
            "Al día".to_string(),
            Tono::Bien,
            None,
            "Shiitake",
        ),
        documento(
            "Contrato de arriendo bodega calle 13",
            "Drive > Legal",
            format!("Vence en {dias_arriendo} días"),
            Tono::Riesgo,
            None,
            "Muscaria",
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn hay_cuatro_personas_con_los_ids_que_usan_los_permisos() {
        let c = andina();
        let ids: Vec<&str> = c.personas.iter().map(|p| p.id.as_str()).collect();
        assert_eq!(ids, vec!["laura", "sofia", "martin", "diego"]);
    }

    #[test]
    fn hay_ocho_clientes_y_solo_dos_son_nuestros() {
        let c = andina();
        assert_eq!(c.clientes.len(), 8);
        let mut nuestros: Vec<&str> = c
            .clientes
            .iter()
            .filter(|x| x.nuestro)
            .map(|x| x.id.as_str())
            .collect();
        nuestros.sort_unstable();
        assert_eq!(nuestros, vec!["la-espiga", "mirador-andino"]);
    }

    #[test]
    fn los_datos_reales_del_material_estan_exactos() {
        let c = andina();
        let cv = c
            .clientes
            .iter()
            .find(|x| x.id == "casa-verde")
            .expect("casa verde");
        assert_eq!(
            (cv.contacto.as_str(), cv.contacto_rol.as_str()),
            ("Paula Ríos", "compras")
        );
        assert_eq!((cv.etapa, cv.valor), (Etapa::Negociacion, 24_000_000));
        let ca = c
            .clientes
            .iter()
            .find(|x| x.id == "cafe-altura")
            .expect("cafe altura");
        assert_eq!(ca.contacto, "Martín Rey");
        let f19 = c
            .facturas
            .iter()
            .find(|f| f.id == "FAC-1019")
            .expect("fac 1019");
        assert_eq!(
            (f19.monto, f19.vence, f19.pagada),
            (7_900_000, Fecha::new(2026, 11, 10), false)
        );
        let f32 = c
            .facturas
            .iter()
            .find(|f| f.id == "FAC-1032")
            .expect("fac 1032");
        assert_eq!(
            (f32.monto, f32.vence),
            (10_500_000, Fecha::new(2026, 11, 28))
        );
        let valores: Vec<(&str, u64)> = c
            .clientes
            .iter()
            .map(|x| (x.id.as_str(), x.valor))
            .collect();
        for par in [
            ("brasa", 15_200_000),
            ("mercado-el-sol", 31_000_000),
            ("trigo-fino", 9_500_000),
            ("la-ceiba", 6_800_000),
            ("cafe-altura", 12_600_000),
        ] {
            assert!(valores.contains(&par), "{par:?}");
        }
        assert_eq!(c.decisiones.len(), 3);
        assert!(c.decisiones.iter().any(|d| d.titulo
            == "Subir 6 % el precio del café desde enero"
            && d.minuto == Some(18)));
        assert!(
            c.decisiones
                .iter()
                .any(|d| d.titulo == "Contratar un conductor para las rutas del norte")
        );
        let docs: Vec<&str> = c.documentos.iter().map(|d| d.nombre.as_str()).collect();
        for n in [
            "Lista de precios 2026",
            "Hoja de cartera",
            "Manual del colaborador 2026",
            "Contrato de arriendo bodega calle 13",
        ] {
            assert!(docs.contains(&n), "falta {n}");
        }
    }

    #[test]
    fn los_ids_son_unicos_y_las_referencias_existen() {
        let c = andina();
        let mut vistos = HashSet::new();
        for r in &c.registros {
            assert!(vistos.insert(r.id.clone()), "registro repetido {}", r.id);
            if let Some(cid) = &r.cliente_id {
                assert!(
                    c.clientes.iter().any(|x| &x.id == cid),
                    "{} apunta a {cid}",
                    r.id
                );
            }
            let autor_ok = c.personas.iter().any(|p| p.id == r.autor_id)
                || c.clientes.iter().any(|x| x.id == r.autor_id);
            assert!(autor_ok, "{} con autor {}", r.id, r.autor_id);
        }
        for f in &c.facturas {
            assert!(c.clientes.iter().any(|x| x.id == f.cliente_id));
        }
        for p in &c.pedidos {
            assert!(c.clientes.iter().any(|x| x.id == p.cliente_id));
        }
        let cids: HashSet<_> = c.clientes.iter().map(|x| x.id.clone()).collect();
        assert_eq!(cids.len(), c.clientes.len());
    }

    #[test]
    fn todo_cliente_tiene_algun_registro_y_su_ultimo_contacto_coincide() {
        let c = andina();
        for cli in &c.clientes {
            let ultima = c
                .registros
                .iter()
                .filter(|r| r.cliente_id.as_deref() == Some(cli.id.as_str()))
                .map(|r| r.fecha)
                .max()
                .unwrap_or_else(|| panic!("{} sin registros", cli.id));
            assert_eq!(ultima, cli.ultimo_contacto, "{}", cli.id);
        }
    }

    #[test]
    fn cada_fuente_conectable_tiene_registros_y_zoom_ninguno() {
        let c = andina();
        for f in [
            Fuente::Gmail,
            Fuente::WhatsApp,
            Fuente::Drive,
            Fuente::Calendar,
            Fuente::Slack,
            Fuente::Reunion,
        ] {
            assert!(
                c.registros.iter().any(|r| r.fuente == f),
                "{f:?} sin registros"
            );
        }
        assert!(c.registros.iter().all(|r| r.fuente != Fuente::Zoom));
    }

    #[test]
    fn las_etiquetas_de_plazo_son_fechas_validas() {
        let c = andina();
        for r in &c.registros {
            for e in r.etiquetas.iter().filter(|e| e.starts_with("plazo:")) {
                let partes: Vec<&str> = e["plazo:".len()..].split('-').collect();
                assert_eq!(partes.len(), 3, "{e}");
                assert!(partes.iter().all(|p| p.parse::<u16>().is_ok()), "{e}");
            }
        }
    }

    #[test]
    fn no_hay_rayas_largas_en_el_texto() {
        let texto = format!("{:?}", andina());
        assert!(!texto.contains('\u{2014}'));
    }
}
