//! Caso de uso 2 (W5): /visita/:cliente, preparar la visita.
//!
//! Junta lo que el cerebro sabe del cliente (quién decide, qué compra, lo prometido, lo abierto,
//! qué proponer), los hallazgos con su cita exacta y un borrador listo para revisar.
//! Todo color sale de las clases de main.css; nada sale sin el sí de Sofía.

use leptos::prelude::*;
use leptos_meta::Title;
use leptos_router::{components::A, hooks::use_params_map};
use memoria::fecha::{Fecha, HOY};
use memoria::model::{
    Accion, Brief, Cita, Cliente, Corpus, Etapa, Fuente, Hallazgo, Pedido, ReglaCompartir,
    TipoAccion, Tono,
};
use memoria::motor::{hallazgos_primer_dia, preparar_visita};

use super::enfriandose::{
    AccionRevisable, canal_texto, cuando, legible, pesos, primer_nombre, sin_correo, usar_listo,
};
use crate::components::{
    AppShell, Avatar, Cifra, DeDondeSalio, Encabezado, Estado, Fila, Pensando, Tarjeta,
    TextoConCodigos,
};
use crate::estado::EstadoApp;

const ESTILO_LISTA: &str = "margin: 0; padding-left: 22px";
const ESTILO_ITEM: &str = "margin: 0 0 8px";

// ---------------------------------------------------------------------------
// Lógica pura (con pruebas nativas)
// ---------------------------------------------------------------------------

/// Todo lo que necesita la pantalla de un cliente.
#[derive(Clone, Debug, PartialEq)]
struct DatosVisita {
    brief: Brief,
    hallazgos: Vec<Hallazgo>,
    borrador: Accion,
}

fn datos_visita(
    corpus: &Corpus,
    cliente_id: &str,
    reglas: &[ReglaCompartir],
) -> Option<DatosVisita> {
    let brief = preparar_visita(corpus, cliente_id, HOY, reglas)?;
    let hallazgos = hallazgos_del_cliente(&hallazgos_primer_dia(corpus, HOY, reglas), cliente_id);
    let borrador = elegir_borrador(&hallazgos, &brief);
    Some(DatosVisita {
        brief,
        hallazgos,
        borrador,
    })
}

fn etapa_texto(etapa: Etapa) -> &'static str {
    match etapa {
        Etapa::Contacto => "Contacto",
        Etapa::Propuesta => "Propuesta",
        Etapa::Negociacion => "Negociación",
        Etapa::Ganado => "Ganado",
    }
}

fn etiqueta_tono(tono: Tono) -> &'static str {
    match tono {
        Tono::Bien => "Buena señal",
        Tono::Atencion => "Ojo con esto",
        Tono::Riesgo => "Riesgo",
        Tono::Neutro => "Dato",
    }
}

/// Los hallazgos que hablan de este cliente (lista nueva; la original no cambia).
fn hallazgos_del_cliente(hallazgos: &[Hallazgo], cliente_id: &str) -> Vec<Hallazgo> {
    hallazgos
        .iter()
        .filter(|h| h.cliente_id.as_deref() == Some(cliente_id))
        .cloned()
        .collect()
}

/// Las fuentes del cierre de la página: las del brief que ningún hallazgo ya muestra arriba.
fn fuentes_del_cierre(brief: &[Cita], hallazgos: &[Hallazgo]) -> Vec<Cita> {
    brief
        .iter()
        .filter(|c| {
            hallazgos
                .iter()
                .all(|h| h.fuentes.iter().all(|f| f.registro_id != c.registro_id))
        })
        .cloned()
        .collect()
}

/// El borrador que dejó Truffle en un hallazgo del cliente; si no hay, uno armado con lo que hay que proponer.
fn elegir_borrador(hallazgos: &[Hallazgo], brief: &Brief) -> Accion {
    hallazgos
        .iter()
        .find_map(|h| h.accion.clone())
        .unwrap_or_else(|| borrador_de_respaldo(brief))
}

/// Borrador armado solo con datos del brief: saludo, los puntos a proponer y cierre.
fn borrador_de_respaldo(brief: &Brief) -> Accion {
    let cliente = &brief.cliente;
    let tipo = match cliente.canal_preferido {
        Fuente::WhatsApp => TipoAccion::BorradorWhatsApp,
        _ => TipoAccion::BorradorCorreo,
    };
    let intro = if brief.que_proponer.is_empty() {
        format!(
            "Antes de vernos, quiero repasar contigo lo de {}.",
            cliente.nombre
        )
    } else {
        let puntos: Vec<String> = brief
            .que_proponer
            .iter()
            .map(|p| format!("- {p}"))
            .collect();
        format!(
            "Antes de vernos, te dejo lo que preparé para {}:\n{}",
            cliente.nombre,
            puntos.join("\n")
        )
    };
    Accion {
        id: format!("visita-{}", cliente.id),
        tipo,
        agente: "Truffle".to_string(),
        para: cliente.contacto.clone(),
        asunto: "Antes de nuestra visita".to_string(),
        cuerpo: format!(
            "Hola, {}.\n\n{intro}\n\nSi te parece, lo repasamos en la visita.\n\nSofía",
            primer_nombre(&cliente.contacto)
        ),
        fuentes: brief.fuentes.clone(),
        requiere_si_de: None,
    }
}

fn linea_pedido(pedido: &Pedido, hoy: Fecha) -> String {
    format!(
        "Último pedido: {} kg de {} a {} el kilo, el {} ({})",
        pedido.kilos,
        pedido.producto,
        pesos(pedido.precio_kilo),
        pedido.fecha.texto_corto(),
        cuando(pedido.fecha.dias_hasta(hoy))
    )
}

// ---------------------------------------------------------------------------
// Pantalla
// ---------------------------------------------------------------------------

#[component]
pub fn Visita() -> impl IntoView {
    let params = use_params_map();
    let estado = EstadoApp::usar();
    let listo = usar_listo();
    let datos = Memo::new(move |_| {
        let id = params.read().get("cliente").unwrap_or_default();
        // Lee las reglas dentro del memo: si Martín aprueba la cartera en Permisos, la visita cambia.
        estado
            .corpus
            .with_value(|c| estado.reglas.with(|r| datos_visita(c, &id, r)))
    });
    view! {
        <AppShell>
            {move || match datos.get() {
                Some(d) => view! { <ContenidoVisita datos=d listo=listo /> }.into_any(),
                None => view! { <ClienteNoEncontrado /> }.into_any(),
            }}
        </AppShell>
    }
}

/// El id no existe o el motor no tiene datos de ese cliente: se ofrece la lista para elegir.
#[component]
fn ClienteNoEncontrado() -> impl IntoView {
    let estado = EstadoApp::usar();
    let clientes: Vec<Cliente> = estado.corpus.with_value(|c| c.clientes.clone());
    let filas = clientes
        .into_iter()
        .map(|c| {
            let ruta = format!("/visita/{}", c.id);
            let sub = format!("{} · {}", etapa_texto(c.etapa), c.contacto);
            view! {
                <Fila titulo=c.nombre subtitulo=sub>
                    <A href=ruta attr:class="boton boton-secundario">
                        "Preparar visita"
                    </A>
                </Fila>
            }
        })
        .collect_view();
    view! {
        <Title text="Preparar visita · Mycelium" />
        <Encabezado
            etiqueta="Preparar visita".to_string()
            titulo="No encuentro a ese cliente".to_string()
            bajada="Elige uno de tu lista y te preparo la visita con todo lo que sabe tu cerebro.".to_string()
        />
        <Tarjeta titulo="Tus clientes".to_string()>{filas}</Tarjeta>
    }
}

#[component]
fn ContenidoVisita(datos: DatosVisita, listo: ReadSignal<bool>) -> impl IntoView {
    let nombre = datos.brief.cliente.nombre.clone();
    let titulo_pestana = format!("Visita a {nombre} · Mycelium");
    view! {
        <Title text=titulo_pestana />
        <Encabezado
            etiqueta="Preparar visita".to_string()
            titulo=format!("Visita a {nombre}")
            bajada=format!(
                "Todo lo que tu cerebro sabe de {nombre}, con la fuente de cada dato. Revisa, ajusta y llévalo a la reunión.",
            )
        />
        <Show
            when=move || listo.get()
            fallback=move || {
                view! {
                    <Pensando texto="Truffle está juntando correos, llamadas y precios de este cliente".to_string() />
                }
            }
        >
            <CuerpoVisita datos=datos.clone() />
        </Show>
    }
}

#[component]
fn CuerpoVisita(datos: DatosVisita) -> impl IntoView {
    let estado = EstadoApp::usar();
    let DatosVisita {
        brief,
        hallazgos,
        borrador,
    } = datos;
    let borrador = legible(estado, borrador);
    let cierre = fuentes_del_cierre(&brief.fuentes, &hallazgos);
    let cliente = brief.cliente.clone();
    let dias_contacto = cliente.ultimo_contacto.dias_hasta(HOY);
    let etapa = etapa_texto(cliente.etapa).to_string();
    let tono_etapa = if cliente.etapa == Etapa::Ganado {
        Tono::Bien
    } else {
        Tono::Neutro
    };
    let aviso_borrador = format!(
        "{} dejó un borrador para {} en {}",
        borrador.agente,
        sin_correo(&borrador.para),
        canal_texto(borrador.tipo)
    );
    let asunto_borrador = borrador.asunto.clone();
    let boton_borrador = format!("Revisar el borrador para {}", primer_nombre(&borrador.para));
    let ultimo_pedido = brief.ultimo_pedido.as_ref().map(|p| linea_pedido(p, HOY));
    let contacto_sub = format!("{} · {}", cliente.contacto_rol, cliente.ciudad);

    view! {
        <div class="rejilla">
            {if cliente.valor > 0 {
                view! {
                    <Cifra
                        valor=pesos(cliente.valor)
                        etiqueta="Oportunidad".to_string()
                        nota=etapa.clone()
                        tono=tono_etapa
                    />
                }
                    .into_any()
            } else {
                view! { <Cifra valor=etapa.clone() etiqueta="Etapa".to_string() tono=tono_etapa /> }
                    .into_any()
            }}
            <Cifra
                valor=cliente.ultimo_contacto.texto_corto()
                etiqueta="Último contacto".to_string()
                nota=cuando(dias_contacto)
            />
        </div>
        <div class="dos-columnas">
            <div class="pila">
                <Tarjeta titulo="Qué proponer".to_string()>
                    <Puntos
                        items=brief.que_proponer.clone()
                        numerada=true
                        vacio="Todavía no hay propuesta armada para este cliente."
                    />
                    <div class="tarjeta-plana pila">
                        <span class="texto-3">{aviso_borrador}</span>
                        <span class="fila-titulo">{asunto_borrador}</span>
                    </div>
                    <AccionRevisable accion=borrador texto=boton_borrador principal=true />
                    <p class="texto-3">"Nada sale sin tu sí. Mycelium deja el borrador y tú lo envías."</p>
                </Tarjeta>
                <Hallazgos hallazgos=hallazgos />
            </div>
            <div class="pila">
                <Tarjeta titulo="Quién decide".to_string()>
                    <div class="fila-h">
                        <Avatar nombre=cliente.contacto.clone() agente=false />
                        <div class="fila-cuerpo">
                            <span class="fila-titulo">{brief.quien_decide.clone()}</span>
                            <span class="fila-sub">{contacto_sub}</span>
                        </div>
                    </div>
                </Tarjeta>
                <Tarjeta titulo="Qué compran".to_string()>
                    <Puntos items=brief.que_compran.clone() vacio="Todavía no hay compras registradas." />
                    {match ultimo_pedido {
                        Some(linea) => view! { <p class="texto-2"><TextoConCodigos texto=linea.clone() /></p> }.into_any(),
                        None => {
                            view! { <p class="texto-3">"Todavía no ha hecho pedidos con nosotros."</p> }
                                .into_any()
                        }
                    }}
                </Tarjeta>
                <Tarjeta titulo="Lo que ya le prometimos".to_string()>
                    <Puntos items=brief.promesas.clone() vacio="No hay promesas registradas." />
                </Tarjeta>
                <Tarjeta titulo="Lo que sigue abierto".to_string()>
                    <Puntos items=brief.problemas_abiertos.clone() vacio="No hay nada abierto. Buena señal." />
                </Tarjeta>
            </div>
        </div>
        {(!cierre.is_empty()).then(|| view! { <Tarjeta><DeDondeSalio citas=cierre /></Tarjeta> })}
    }
}

/// Lista con viñetas o números. Si está vacía, dice por qué en vez de dejar un hueco.
#[component]
pub(super) fn Puntos(
    items: Vec<String>,
    #[prop(optional)] numerada: bool,
    vacio: &'static str,
) -> impl IntoView {
    if items.is_empty() {
        return view! { <p class="texto-3">{vacio}</p> }.into_any();
    }
    let filas = items
        .into_iter()
        .map(|i| view! { <li class="texto" style=ESTILO_ITEM><TextoConCodigos texto=i.clone() /></li> })
        .collect_view();
    if numerada {
        return view! { <ol style=ESTILO_LISTA>{filas}</ol> }.into_any();
    }
    view! { <ul style=ESTILO_LISTA>{filas}</ul> }.into_any()
}

/// Lo que el cerebro encontró de este cliente, cada hallazgo con su cita exacta.
#[component]
fn Hallazgos(hallazgos: Vec<Hallazgo>) -> impl IntoView {
    if hallazgos.is_empty() {
        return ().into_any();
    }
    let filas = hallazgos
        .into_iter()
        .map(|h| {
            view! {
                <div class="pila">
                    <Estado texto=etiqueta_tono(h.tono).to_string() tono=h.tono />
                    <span class="fila-titulo"><TextoConCodigos texto=h.titulo.clone() /></span>
                    <p class="texto-2"><TextoConCodigos texto=h.detalle.clone() /></p>
                    <DeDondeSalio citas=h.fuentes />
                </div>
            }
        })
        .collect_view();
    view! { <Tarjeta titulo="Lo que encontró tu cerebro".to_string()>{filas}</Tarjeta> }.into_any()
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use memoria::fecha::Fecha;

    fn cliente(canal: Fuente) -> Cliente {
        Cliente {
            id: "casa-verde".to_string(),
            nombre: "Hotel Casa Verde".to_string(),
            segmento: "Hotel".to_string(),
            contacto: "Paula Ríos".to_string(),
            contacto_rol: "compras".to_string(),
            ciudad: "Medellín".to_string(),
            canal_preferido: canal,
            etapa: Etapa::Negociacion,
            valor: 24_000_000,
            ultimo_contacto: Fecha::new(2026, 11, 23),
            nuestro: false,
        }
    }

    fn cita() -> Cita {
        Cita {
            registro_id: "r1".to_string(),
            fuente: Fuente::Reunion,
            ubicacion: "Llamada con Paula, 23 de noviembre (minuto 14)".to_string(),
            detalle: "minuto 14".to_string(),
        }
    }

    fn brief(canal: Fuente, que_proponer: &[&str]) -> Brief {
        Brief {
            cliente: cliente(canal),
            quien_decide: "Paula Ríos, compras".to_string(),
            que_compran: vec!["Café de origen, 120 kg al mes".to_string()],
            ultimo_pedido: None,
            promesas: Vec::new(),
            problemas_abiertos: Vec::new(),
            que_proponer: que_proponer.iter().map(|p| p.to_string()).collect(),
            fuentes: vec![cita()],
        }
    }

    fn hallazgo(id: &str, cliente_id: Option<&str>, con_accion: bool) -> Hallazgo {
        Hallazgo {
            id: id.to_string(),
            titulo: "Titulo".to_string(),
            detalle: "Detalle".to_string(),
            tono: Tono::Atencion,
            cliente_id: cliente_id.map(str::to_string),
            fuentes: vec![cita()],
            accion: con_accion.then(|| Accion {
                id: format!("accion-{id}"),
                tipo: TipoAccion::BorradorCorreo,
                agente: "Truffle".to_string(),
                para: "Paula Ríos".to_string(),
                asunto: "Asunto de Truffle".to_string(),
                cuerpo: "Cuerpo de Truffle".to_string(),
                fuentes: Vec::new(),
                requiere_si_de: None,
            }),
        }
    }

    #[test]
    fn la_etapa_se_escribe_en_espanol() {
        assert_eq!(etapa_texto(Etapa::Contacto), "Contacto");
        assert_eq!(etapa_texto(Etapa::Propuesta), "Propuesta");
        assert_eq!(etapa_texto(Etapa::Negociacion), "Negociación");
        assert_eq!(etapa_texto(Etapa::Ganado), "Ganado");
    }

    #[test]
    fn solo_quedan_los_hallazgos_del_cliente() {
        let todos = vec![
            hallazgo("h1", Some("casa-verde"), true),
            hallazgo("h2", Some("cafe-altura"), true),
            hallazgo("h3", None, false),
        ];
        let suyos = hallazgos_del_cliente(&todos, "casa-verde");
        assert_eq!(suyos.len(), 1);
        assert_eq!(suyos[0].id, "h1");
        assert_eq!(todos.len(), 3);
        assert!(hallazgos_del_cliente(&todos, "nadie").is_empty());
    }

    #[test]
    fn el_borrador_de_truffle_gana_al_de_respaldo() {
        let hs = vec![
            hallazgo("h1", Some("casa-verde"), false),
            hallazgo("h2", Some("casa-verde"), true),
        ];
        let b = brief(Fuente::Gmail, &["Mandar la ficha técnica"]);
        let elegido = elegir_borrador(&hs, &b);
        assert_eq!(elegido.id, "accion-h2");
        assert_eq!(elegido.cuerpo, "Cuerpo de Truffle");
    }

    #[test]
    fn sin_borrador_de_truffle_se_arma_uno_con_lo_que_hay_que_proponer() {
        let b = brief(
            Fuente::Gmail,
            &["Mandar la ficha técnica", "Cerrar antes del 4 de diciembre"],
        );
        let a = elegir_borrador(&[], &b);
        assert_eq!(a.tipo, TipoAccion::BorradorCorreo);
        assert_eq!(a.para, "Paula Ríos");
        assert_eq!(a.id, "visita-casa-verde");
        assert!(a.cuerpo.starts_with("Hola, Paula."));
        assert!(
            a.cuerpo
                .contains("- Mandar la ficha técnica\n- Cerrar antes del 4 de diciembre")
        );
        assert!(a.cuerpo.ends_with("Sofía"));
        assert_eq!(a.fuentes, b.fuentes);
        assert_eq!(a.requiere_si_de, None);
    }

    #[test]
    fn el_respaldo_sigue_el_canal_preferido_y_no_inventa_puntos() {
        let b = brief(Fuente::WhatsApp, &[]);
        let a = borrador_de_respaldo(&b);
        assert_eq!(a.tipo, TipoAccion::BorradorWhatsApp);
        assert!(!a.cuerpo.contains("- "));
    }

    #[test]
    fn el_ultimo_pedido_se_cuenta_en_una_linea() {
        let p = Pedido {
            id: "p1".to_string(),
            cliente_id: "cafe-altura".to_string(),
            fecha: Fecha::new(2026, 11, 9),
            producto: "Café de origen".to_string(),
            kilos: 80,
            precio_kilo: 44_000,
        };
        assert_eq!(
            linea_pedido(&p, Fecha::new(2026, 11, 23)),
            "Último pedido: 80 kg de Café de origen a $44.000 el kilo, el 9 nov (hace 14 días)"
        );
    }

    #[test]
    fn cada_tono_tiene_su_etiqueta() {
        assert_eq!(etiqueta_tono(Tono::Bien), "Buena señal");
        assert_eq!(etiqueta_tono(Tono::Atencion), "Ojo con esto");
        assert_eq!(etiqueta_tono(Tono::Riesgo), "Riesgo");
        assert_eq!(etiqueta_tono(Tono::Neutro), "Dato");
    }

    #[test]
    fn el_archivo_no_tiene_rayas_largas_ni_colores_fijos() {
        let fuente = include_str!("visita.rs");
        assert!(!fuente.contains('\u{2014}'));
        for patron in [["rg", "b("], ["hs", "l("]] {
            assert!(!fuente.contains(&patron.concat()));
        }
    }

    fn cita_de(registro: &str) -> Cita {
        Cita {
            registro_id: registro.to_string(),
            ..cita()
        }
    }

    #[test]
    fn el_cierre_no_repite_las_fuentes_que_ya_muestran_los_hallazgos() {
        let brief = vec![cita_de("r1"), cita_de("r2"), cita_de("r3")];
        let mut h = hallazgo("h1", Some("casa-verde"), false);
        h.fuentes = vec![cita_de("r1"), cita_de("r3")];
        let cierre = fuentes_del_cierre(&brief, &[h]);
        assert_eq!(cierre, vec![cita_de("r2")]);
        assert_eq!(brief.len(), 3);
        assert_eq!(fuentes_del_cierre(&brief, &[]), brief);
    }

    #[test]
    fn en_casa_verde_ninguna_fuente_se_pinta_dos_veces() {
        use memoria::corpus::andina;
        use memoria::permisos::{aprobar, reglas_propuestas};
        let c = andina();
        for reglas in [
            reglas_propuestas(),
            aprobar(&reglas_propuestas(), "fin-ventas-cartera"),
        ] {
            let datos = datos_visita(&c, "casa-verde", &reglas).expect("datos");
            let cierre = fuentes_del_cierre(&datos.brief.fuentes, &datos.hallazgos);
            for cita in &cierre {
                assert!(
                    datos
                        .hallazgos
                        .iter()
                        .all(|h| h.fuentes.iter().all(|f| f.registro_id != cita.registro_id)),
                    "se repite {}",
                    cita.registro_id
                );
            }
        }
    }

    #[test]
    fn la_visita_a_cafe_altura_sigue_las_reglas_de_cartera() {
        use memoria::corpus::andina;
        use memoria::permisos::{aprobar, reglas_propuestas};
        let c = andina();
        let sin = datos_visita(&c, "cafe-altura", &reglas_propuestas()).expect("datos");
        let texto = format!("{sin:?}");
        assert!(
            !texto.contains("FAC-") && !texto.contains("Hoja de cartera"),
            "{texto}"
        );
        assert!(!sin.borrador.cuerpo.trim().is_empty());
        let aprobadas = aprobar(&reglas_propuestas(), "fin-ventas-cartera");
        let con = datos_visita(&c, "cafe-altura", &aprobadas).expect("datos");
        assert!(format!("{con:?}").contains("FAC-1019"));
    }
}
