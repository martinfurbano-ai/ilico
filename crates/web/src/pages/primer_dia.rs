//! Pantalla Primer día (W4): lo que el cerebro ya sabe y lo que quedó guardado.
//!
//! Orden: resumen de lo leído, los hallazgos de Celia (con su borrador en el panel de
//! aprobación), los archivos markdown que dejó el onboarding, los casos de uso de cada día y
//! un solo botón principal hacia el Home. Todo el color sale de las clases de main.css.

mod archivos;
mod markdown;

use std::time::Duration;

use leptos::prelude::*;
use leptos_router::hooks::use_navigate;
use memoria::fecha::HOY;
use memoria::model::{
    Accion, Area, Cliente, Corpus, Fuente, Hallazgo, Nivel, ReglaCompartir, TipoAccion, Tono,
};
use memoria::motor::{hallazgos_primer_dia, mapa};
use memoria::permisos::nivel_para;

use crate::components::{
    AppShell, Boton, DeDondeSalio, Encabezado, Estado, Fila, PanelAprobacion, Pensando, Tarjeta,
    Variante,
};
use crate::estado::EstadoApp;
use archivos::SeccionArchivos;

/// Pausa corta en la que Celia "arma" el primer día (estado de carga real de la pantalla).
const ESPERA_CELIA_MS: u64 = 600;
const RUTA_HOME: &str = "/inicio";
const RUTA_PERMISOS: &str = "/permisos";
const ID_VISITA_RESPALDO: &str = "hotel-casa-verde";
/// Fuentes que Laura ya conectó: todas menos Zoom (CONCEPTO v2).
const FUENTES_DE_LAURA: [Fuente; 6] = [
    Fuente::Gmail,
    Fuente::WhatsApp,
    Fuente::Drive,
    Fuente::Calendar,
    Fuente::Slack,
    Fuente::Reunion,
];

// ---------------------------------------------------------------------------
// Lógica pura (con pruebas nativas)
// ---------------------------------------------------------------------------

/// Si Sofía no pasó por la entrevista, valen las fuentes que Laura ya conectó.
fn fuentes_efectivas(elegidas: &[Fuente]) -> Vec<Fuente> {
    if elegidas.is_empty() {
        return FUENTES_DE_LAURA.to_vec();
    }
    elegidas.to_vec()
}

fn nombre_fuente(f: Fuente) -> &'static str {
    match f {
        Fuente::Gmail => "Gmail",
        Fuente::WhatsApp => "WhatsApp",
        Fuente::Drive => "Drive",
        Fuente::Calendar => "Calendar",
        Fuente::Slack => "Slack",
        Fuente::Reunion => "las reuniones",
        Fuente::Zoom => "Zoom",
    }
}

/// "Gmail, Drive y las reuniones." con lo conectado, y lo que falta aparte.
fn linea_fuentes(conectadas: &[Fuente]) -> String {
    let nombres: Vec<&str> = conectadas.iter().map(|f| nombre_fuente(*f)).collect();
    let lista = match nombres.as_slice() {
        [] => "Ninguna todavía".to_string(),
        [uno] => (*uno).to_string(),
        [resto @ .., ultimo] => format!("{} y {}", resto.join(", "), ultimo),
    };
    if conectadas.contains(&Fuente::Zoom) {
        return format!("Conectadas: {lista}.");
    }
    format!("Conectadas: {lista}. Falta Zoom, para que Celia escuche tus reuniones.")
}

/// Miles con punto, como se escribe en Colombia: 12480 pasa a "12.480".
fn miles(n: u32) -> String {
    let digitos = n.to_string();
    let largo = digitos.len();
    digitos
        .chars()
        .enumerate()
        .fold(String::new(), |mut acum, (i, c)| {
            if i > 0 && (largo - i).is_multiple_of(3) {
                acum.push('.');
            }
            acum.push(c);
            acum
        })
}

/// Cifras del resumen: (valor, etiqueta). Los conteos salen del mapa de la empresa.
fn resumen_cerebro(c: &Corpus) -> Vec<(String, String)> {
    let conteos = mapa(c).conteos;
    let de = |f: Fuente| conteos.iter().find(|(x, _)| *x == f).map(|(_, n)| *n);
    let mut cifras: Vec<(String, String)> = [
        (Fuente::Gmail, "correos leídos en Gmail"),
        (Fuente::Drive, "archivos en Drive"),
        (Fuente::Reunion, "reuniones transcritas"),
    ]
    .into_iter()
    .filter_map(|(f, etiqueta)| de(f).map(|n| (miles(n), etiqueta.to_string())))
    .collect();
    cifras.push((
        miles(c.clientes.len() as u32),
        "clientes que sigues".to_string(),
    ));
    cifras
}

fn con_id(ids: &[String], id: &str) -> Vec<String> {
    if ids.iter().any(|i| i == id) {
        return ids.to_vec();
    }
    [ids, &[id.to_string()]].concat()
}

fn sin_id(ids: &[String], id: &str) -> Vec<String> {
    ids.iter().filter(|i| *i != id).cloned().collect()
}

fn etiqueta_tono(t: Tono) -> &'static str {
    match t {
        Tono::Bien => "Va bien",
        Tono::Atencion => "Conviene mirarlo",
        Tono::Riesgo => "Pide cuidado",
        Tono::Neutro => "Para saber",
    }
}

fn texto_ver(a: &Accion) -> String {
    match a.tipo {
        TipoAccion::BorradorCorreo => "Ver el borrador del correo",
        TipoAccion::BorradorWhatsApp => "Ver el borrador de WhatsApp",
        TipoAccion::PedirAprobacion => "Ver lo que se mandaría",
        TipoAccion::AgendarLlamada => "Ver la llamada",
    }
    .to_string()
}

/// Lo que quedó hecho cuando Sofía dio su sí. Mycelium solo deja borradores: ella envía.
fn texto_resultado(a: &Accion) -> String {
    match a.tipo {
        TipoAccion::BorradorCorreo => "Borrador listo en Gmail. Tú lo envías.".to_string(),
        TipoAccion::BorradorWhatsApp => "Borrador listo en WhatsApp. Tú lo envías.".to_string(),
        TipoAccion::PedirAprobacion => format!(
            "En la Bandeja de {}.",
            a.requiere_si_de.as_deref().unwrap_or("quien decide")
        ),
        TipoAccion::AgendarLlamada => "Llamada lista en tu Calendar.".to_string(),
    }
}

/// ¿El hallazgo se apoya en la cartera de Finanzas (por sus fuentes)?
fn usa_cartera(h: &Hallazgo) -> bool {
    h.fuentes.iter().any(|f| {
        let lugar = f.ubicacion.to_lowercase();
        lugar.contains("finanzas") || lugar.contains("cartera")
    })
}

/// Si la cartera todavía no se comparte con Ventas, un hallazgo que la usa no se muestra.
fn hallazgo_bloqueado(h: &Hallazgo, reglas: &[ReglaCompartir]) -> bool {
    usa_cartera(h) && nivel_para(reglas, Area::Finanzas, Area::Ventas, "cartera") == Nivel::Nunca
}

/// Casa Verde si existe, si no el primer cliente: a quién apunta "Preparar una visita".
fn id_visita(clientes: &[Cliente]) -> String {
    clientes
        .iter()
        .find(|c| c.nombre.contains("Casa Verde"))
        .or(clientes.first())
        .map(|c| c.id.clone())
        .unwrap_or_else(|| ID_VISITA_RESPALDO.to_string())
}

// ---------------------------------------------------------------------------
// Pantalla
// ---------------------------------------------------------------------------

#[component]
pub fn PrimerDia() -> impl IntoView {
    let estado = EstadoApp::usar();
    let navegar = use_navigate();
    let listo = RwSignal::new(false);
    set_timeout(
        move || {
            let _ = listo.try_set(true);
        },
        Duration::from_millis(ESPERA_CELIA_MS),
    );
    let abierta = RwSignal::new(None::<Accion>);
    let hallazgos = Memo::new(move |_| estado.corpus.with_value(|c| hallazgos_primer_dia(c, HOY)));
    let cifras = estado.corpus.with_value(resumen_cerebro);
    let conectadas = Memo::new(move |_| estado.fuentes_conectadas.with(|f| fuentes_efectivas(f)));
    let visita = estado.corpus.with_value(|c| id_visita(&c.clientes));

    let abrir = Callback::new(move |a: Accion| abierta.set(Some(a)));
    let cerrar = Callback::new(move |_| abierta.set(None));
    let aprobar = Callback::new(move |id: String| {
        estado.acciones_aprobadas.update(|v| *v = con_id(v, &id));
        estado.acciones_descartadas.update(|v| *v = sin_id(v, &id));
        abierta.set(None);
    });
    let descartar = Callback::new(move |id: String| {
        estado.acciones_descartadas.update(|v| *v = con_id(v, &id));
        estado.acciones_aprobadas.update(|v| *v = sin_id(v, &id));
        abierta.set(None);
    });
    let al_home = Callback::new(move |_| navegar(RUTA_HOME, Default::default()));

    let celdas = cifras
        .into_iter()
        .map(|(valor, etiqueta)| {
            view! {
                <div class="tarjeta-plana pila" style="gap: 4px">
                    <span class="cifra">{valor}</span>
                    <span class="texto-2">{etiqueta}</span>
                </div>
            }
        })
        .collect_view();

    view! {
        <AppShell>
            <Encabezado
                etiqueta="Primer día".to_string()
                titulo="Lo que tu equipo ya sabe y tú no".to_string()
                bajada="Celia leyó tus fuentes antes de que llegaras, Sofía. Esto es lo primero que encontró."
                    .to_string()
            />
            <div class="tarjeta subir">
                <span class="etiqueta">"Lo que Celia ya leyó"</span>
                <div style="display: grid; grid-template-columns: repeat(auto-fit, minmax(150px, 1fr)); gap: 12px">
                    {celdas}
                </div>
                <p class="texto-3">{move || linea_fuentes(&conectadas.get())}</p>
            </div>

            <section class="pila escalonado" aria-labelledby="titulo-hallazgos">
                <h2 class="titulo-l" id="titulo-hallazgos">"Para mirar hoy"</h2>
                {move || {
                    if !listo.get() {
                        return view! {
                            <div class="tarjeta">
                                <Pensando texto="Celia está armando tu primer día".to_string() />
                            </div>
                        }
                        .into_any();
                    }
                    let lista = hallazgos.get();
                    if lista.is_empty() {
                        return view! {
                            <div class="tarjeta">
                                <p class="texto-2">
                                    "Todavía no hay nada para mirar. Cuando Celia termine de leer, aparecerá aquí."
                                </p>
                            </div>
                        }
                        .into_any();
                    }
                    lista
                        .into_iter()
                        .map(|h| view! { <TarjetaHallazgo h=h abrir=abrir /> })
                        .collect_view()
                        .into_any()
                }}
            </section>

            <SeccionArchivos />

            <section class="pila" aria-labelledby="titulo-diario">
                <h2 class="titulo-l" id="titulo-diario">"Lo que vas a usar todos los días"</h2>
                <div class="tarjeta subir">
                    <Fila
                        titulo="Clientes que se enfrían".to_string()
                        subtitulo="Quién no te ha respondido en dos semanas, con un borrador listo.".to_string()
                    >
                        <a
                            class="boton boton-secundario"
                            href="/enfriandose"
                            aria-label="Abrir: clientes que se enfrían"
                        >
                            "Abrir"
                        </a>
                    </Fila>
                    <Fila
                        titulo="Preparar una visita".to_string()
                        subtitulo="Todo sobre Hotel Casa Verde antes de llegar.".to_string()
                    >
                        <a
                            class="boton boton-secundario"
                            href=format!("/visita/{visita}")
                            aria-label="Abrir: preparar una visita"
                        >
                            "Abrir"
                        </a>
                    </Fila>
                    <Fila
                        titulo="Decidir un descuento".to_string()
                        subtitulo="Si puedes darle 8 % a Café Altura, y por qué.".to_string()
                    >
                        <a
                            class="boton boton-secundario"
                            href="/descuento"
                            aria-label="Abrir: decidir un descuento"
                        >
                            "Abrir"
                        </a>
                    </Fila>
                    <Fila
                        titulo="Pregúntale a tu cerebro".to_string()
                        subtitulo="Escribe una duda y te responde con su fuente.".to_string()
                    >
                        <a
                            class="boton boton-secundario"
                            href="/preguntale"
                            aria-label="Abrir: pregúntale a tu cerebro"
                        >
                            "Abrir"
                        </a>
                    </Fila>
                </div>
            </section>

            <Tarjeta>
                <h2 class="titulo-m">"Tu cerebro de ventas está listo"</h2>
                <p class="texto-2">
                    "Celia seguirá leyendo y te avisará. En tu Home está todo lo que espera tu sí."
                </p>
                <div>
                    <Boton
                        texto="Ir a tu Home".to_string()
                        variante=Variante::Primario
                        al_hacer_clic=al_home
                    />
                </div>
            </Tarjeta>

            {move || {
                abierta
                    .get()
                    .map(|a| {
                        view! {
                            <PanelAprobacion
                                accion=a
                                al_aprobar=aprobar
                                al_descartar=descartar
                                al_cerrar=cerrar
                            />
                        }
                    })
            }}
        </AppShell>
    }
}

/// Botón de la tarjeta con nombre accesible que dice de qué hallazgo habla.
#[component]
fn BotonVer(
    #[prop(into)] texto: Signal<String>,
    aria: String,
    al_hacer_clic: Callback<()>,
) -> impl IntoView {
    view! {
        <button
            type="button"
            class="boton boton-secundario"
            aria-label=aria
            on:click=move |_| al_hacer_clic.run(())
        >
            {move || texto.get()}
        </button>
    }
}

/// Un hallazgo de Celia: qué pasa, por qué lo sabe y el borrador que Truffle dejó listo.
#[component]
fn TarjetaHallazgo(h: Hallazgo, abrir: Callback<Accion>) -> impl IntoView {
    let estado = EstadoApp::usar();
    let bloqueado = {
        let h = h.clone();
        Memo::new(move |_| estado.reglas.with(|r| hallazgo_bloqueado(&h, r)))
    };
    let cliente = h
        .cliente_id
        .as_ref()
        .and_then(|id| {
            estado.corpus.with_value(|c| {
                c.clientes
                    .iter()
                    .find(|x| &x.id == id)
                    .map(|x| x.nombre.clone())
            })
        })
        .unwrap_or_else(|| "Un cliente".to_string());
    let dueno_cartera = estado.corpus.with_value(|c| {
        estado.reglas.with_untracked(|r| {
            r.iter()
                .find(|x| x.dato.to_lowercase().contains("cartera"))
                .map(|x| super::permisos::nombre_dueno(&c.personas, &x.dueno_id))
        })
    });
    let dueno_cartera = dueno_cartera.unwrap_or_else(|| "Finanzas".to_string());

    view! {
        <article class="tarjeta subir">
            {move || {
                if bloqueado.get() {
                    return view! {
                        <Estado texto=format!("Espera el sí de {dueno_cartera}") tono=Tono::Atencion />
                        <h3 class="titulo-m">{format!("{cliente}: hay un hallazgo que usa la cartera")}</h3>
                        <p class="texto-2">
                            "Ese hallazgo usa la cartera de Finanzas y todavía no la ves. Se muestra cuando se apruebe en Permisos."
                        </p>
                        <div>
                            <a class="boton boton-secundario" href=RUTA_PERMISOS>"Ir a Permisos"</a>
                        </div>
                    }
                    .into_any();
                }
                vista_hallazgo(h.clone(), abrir).into_any()
            }}
        </article>
    }
}

fn vista_hallazgo(h: Hallazgo, abrir: Callback<Accion>) -> impl IntoView {
    let estado = EstadoApp::usar();
    let accion = h.accion.clone();
    let id_accion = accion.as_ref().map(|a| a.id.clone());
    let hecha = {
        let id = id_accion.clone();
        move || {
            id.as_ref()
                .is_some_and(|i| estado.acciones_aprobadas.with(|v| v.contains(i)))
        }
    };
    let descartada = {
        let id = id_accion.clone();
        move || {
            id.as_ref()
                .is_some_and(|i| estado.acciones_descartadas.with(|v| v.contains(i)))
        }
    };
    let resultado = accion.as_ref().map(texto_resultado).unwrap_or_default();
    let boton = accion.map(|a| {
        let base = texto_ver(&a);
        let aria = format!("{base}: {}", h.titulo);
        let (hecha, descartada) = (hecha.clone(), descartada.clone());
        let texto = Signal::derive(move || {
            if hecha() {
                "Ver otra vez el borrador".to_string()
            } else if descartada() {
                "Volver a ver el borrador".to_string()
            } else {
                base.clone()
            }
        });
        view! { <BotonVer texto=texto aria=aria al_hacer_clic=Callback::new(move |_| abrir.run(a.clone())) /> }
    });
    view! {
        <Estado texto=etiqueta_tono(h.tono).to_string() tono=h.tono />
        <h3 class="titulo-m">{h.titulo.clone()}</h3>
        <p class="texto-2">{h.detalle.clone()}</p>
        <DeDondeSalio citas=h.fuentes.clone() />
        <div class="fila-h">
            {boton}
            {move || hecha().then(|| view! { <Estado texto=resultado.clone() tono=Tono::Bien /> })}
            {move || descartada().then(|| view! { <Estado texto="Lo descartaste.".to_string() tono=Tono::Neutro /> })}
        </div>
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use memoria::corpus::andina;
    use memoria::model::{Cita, Etapa};
    use memoria::permisos::{aprobar, reglas_propuestas};

    fn cita(ubicacion: &str) -> Cita {
        Cita {
            registro_id: "r".to_string(),
            fuente: Fuente::Drive,
            ubicacion: ubicacion.to_string(),
            detalle: String::new(),
        }
    }

    fn hallazgo(ubicaciones: &[&str]) -> Hallazgo {
        Hallazgo {
            id: "h".to_string(),
            titulo: "Titulo".to_string(),
            detalle: "Detalle".to_string(),
            tono: Tono::Riesgo,
            cliente_id: None,
            fuentes: ubicaciones.iter().map(|u| cita(u)).collect(),
            accion: None,
        }
    }

    fn accion(tipo: TipoAccion, requiere: Option<&str>) -> Accion {
        Accion {
            id: "a".to_string(),
            tipo,
            agente: "Truffle".to_string(),
            para: "Paula".to_string(),
            asunto: "Asunto".to_string(),
            cuerpo: "Cuerpo".to_string(),
            fuentes: Vec::new(),
            requiere_si_de: requiere.map(str::to_string),
        }
    }

    #[test]
    fn miles_con_punto_como_en_colombia() {
        assert_eq!(miles(0), "0");
        assert_eq!(miles(186), "186");
        assert_eq!(miles(1204), "1.204");
        assert_eq!(miles(12480), "12.480");
        assert_eq!(miles(1_234_567), "1.234.567");
    }

    #[test]
    fn sin_entrevista_valen_las_fuentes_de_laura_y_no_hay_zoom() {
        let por_defecto = fuentes_efectivas(&[]);
        assert_eq!(por_defecto.len(), 6);
        assert!(!por_defecto.contains(&Fuente::Zoom));
        assert_eq!(fuentes_efectivas(&[Fuente::Gmail]), vec![Fuente::Gmail]);
    }

    #[test]
    fn la_linea_de_fuentes_nombra_lo_conectado_y_lo_que_falta() {
        let linea = linea_fuentes(&FUENTES_DE_LAURA);
        assert!(
            linea.starts_with(
                "Conectadas: Gmail, WhatsApp, Drive, Calendar, Slack y las reuniones."
            )
        );
        assert!(linea.ends_with("Falta Zoom, para que Celia escuche tus reuniones."));
        assert_eq!(
            linea_fuentes(&[Fuente::Gmail, Fuente::Zoom]),
            "Conectadas: Gmail y Zoom."
        );
        assert_eq!(
            linea_fuentes(&[]),
            "Conectadas: Ninguna todavía. Falta Zoom, para que Celia escuche tus reuniones."
        );
        assert!(!linea.contains('\u{2014}'));
    }

    #[test]
    fn el_resumen_trae_correos_archivos_reuniones_y_clientes() {
        let cifras = resumen_cerebro(&andina());
        assert_eq!(cifras.len(), 4);
        assert_eq!(
            cifras[0],
            ("12.480".to_string(), "correos leídos en Gmail".to_string())
        );
        assert_eq!(cifras[1].0, "1.204");
        assert_eq!(cifras[2].0, "186");
        assert_eq!(cifras[3].1, "clientes que sigues");
    }

    #[test]
    fn las_listas_de_ids_no_repiten_ni_mutan() {
        let a = con_id(&[], "x");
        assert_eq!(con_id(&a, "x"), ["x"]);
        assert_eq!(con_id(&a, "y"), ["x", "y"]);
        assert_eq!(a, ["x"]);
        assert!(sin_id(&a, "x").is_empty());
    }

    #[test]
    fn textos_de_accion_segun_tipo() {
        assert_eq!(
            texto_ver(&accion(TipoAccion::BorradorCorreo, None)),
            "Ver el borrador del correo"
        );
        assert_eq!(
            texto_resultado(&accion(TipoAccion::BorradorCorreo, None)),
            "Borrador listo en Gmail. Tú lo envías."
        );
        assert_eq!(
            texto_resultado(&accion(TipoAccion::PedirAprobacion, Some("Martín"))),
            "En la Bandeja de Martín."
        );
        assert_eq!(
            texto_resultado(&accion(TipoAccion::PedirAprobacion, None)),
            "En la Bandeja de quien decide."
        );
        assert_eq!(
            texto_ver(&accion(TipoAccion::AgendarLlamada, None)),
            "Ver la llamada"
        );
    }

    #[test]
    fn el_hallazgo_de_cartera_espera_el_si_de_finanzas() {
        let con_cartera = hallazgo(&[
            "WhatsApp de Martín Rey",
            "Drive > Finanzas > Hoja de cartera",
        ]);
        let sin_cartera = hallazgo(&["Correo de Paula, 18 de noviembre"]);
        assert!(usa_cartera(&con_cartera));
        assert!(!usa_cartera(&sin_cartera));
        let propuestas = reglas_propuestas();
        assert!(hallazgo_bloqueado(&con_cartera, &propuestas));
        assert!(!hallazgo_bloqueado(&sin_cartera, &propuestas));
        let aprobadas = aprobar(&propuestas, "fin-ventas-cartera");
        assert!(!hallazgo_bloqueado(&con_cartera, &aprobadas));
    }

    #[test]
    fn los_hallazgos_reales_de_andina_se_bloquean_solo_el_de_cafe_altura() {
        let c = andina();
        let propuestas = reglas_propuestas();
        let bloqueados: Vec<String> = hallazgos_primer_dia(&c, HOY)
            .into_iter()
            .filter(|h| hallazgo_bloqueado(h, &propuestas))
            .map(|h| h.titulo)
            .collect();
        assert_eq!(bloqueados.len(), 1, "{bloqueados:?}");
        assert!(bloqueados[0].contains("Café Altura"));
    }

    #[test]
    fn la_visita_apunta_a_casa_verde_y_cae_al_primero() {
        let cliente = |id: &str, nombre: &str| Cliente {
            id: id.to_string(),
            nombre: nombre.to_string(),
            segmento: String::new(),
            contacto: String::new(),
            contacto_rol: String::new(),
            ciudad: String::new(),
            canal_preferido: Fuente::Gmail,
            etapa: Etapa::Contacto,
            valor: 0,
            ultimo_contacto: HOY,
            nuestro: false,
        };
        let lista = vec![
            cliente("a", "Café Altura"),
            cliente("b", "Hotel Casa Verde"),
        ];
        assert_eq!(id_visita(&lista), "b");
        assert_eq!(id_visita(&lista[..1]), "a");
        assert_eq!(id_visita(&[]), "hotel-casa-verde");
    }
}
