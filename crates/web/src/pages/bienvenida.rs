//! Pantalla Bienvenida (W2, A18): primer contacto con Celia. Una promesa y un botón: Empezar.
//! Si el navegador ya trae una sesión con avance (localStorage), en lugar de Empezar se ofrecen
//! dos caminos: "Seguir donde quedaste" y "Empezar de nuevo". Esta pantalla es el único sitio del
//! reinicio total de la sesión (`EstadoApp::reiniciar_sesion`).

use std::time::Duration;

use leptos::{html, prelude::*};
use leptos_meta::Title;
use leptos_router::components::A;
use leptos_router::hooks::use_navigate;
use memoria::fecha::{Fecha, HOY};
use wasm_bindgen::JsCast;

use super::entrevista::{FUENTES_DE_LAURA, cita_de_fuente};
use crate::components::{
    AppShell, Avatar, Boton, ChipFuente, Encabezado, Fila, TamanoAvatar, Tarjeta, Variante,
};
use crate::estado::{EstadoApp, Sesion};

/// A dónde lleva "Empezar" y "Empezar de nuevo".
const RUTA_ENTREVISTA: &str = "/entrevista";
/// A dónde lleva "Seguir donde quedaste" cuando la entrevista ya terminó o nunca se tocó.
const RUTA_INICIO: &str = "/inicio";

/// Confirmación en línea de "Empezar de nuevo" (mismo patrón que "Volver a empezar" de /permisos).
const PREGUNTA_REINICIO: &str = "¿Borrar tus respuestas y decisiones?";
const BOTON_CONFIRMAR_REINICIO: &str = "Sí, empezar de nuevo";
const BOTON_CANCELAR_REINICIO: &str = "Cancelar";
const AVISO_REINICIO_CANCELADO: &str = "Sigues donde estabas: tus respuestas se quedan.";
/// Sin aro de foco: el foco se mueve al texto para leerlo, no para escribir en él.
const SIN_ARO: &str = "outline: none";

/// Escape cierra la confirmación en línea, pero solo si está abierta.
fn cierra_la_confirmacion(tecla: &str, confirmando: bool) -> bool {
    confirmando && tecla == "Escape"
}

/// El pie "Empezar de nuevo borra..." repite la pregunta de la confirmación: sobra mientras se ve.
fn pie_del_reinicio_visible(confirmando: bool) -> bool {
    !confirmando
}

/// Devuelve el foco al botón de la fila cuando la vista ya se pintó.
fn enfocar_boton_luego(fila: NodeRef<html::Div>) {
    set_timeout(
        move || {
            let Some(Some(fila)) = fila.try_get_untracked() else {
                return;
            };
            if let Ok(Some(boton)) = fila.query_selector("button")
                && let Ok(boton) = boton.dyn_into::<web_sys::HtmlElement>()
            {
                let _ = boton.focus();
            }
        },
        Duration::ZERO,
    );
}

/// Mueve el foco a un texto que acaba de aparecer, cuando la vista ya se pintó.
fn enfocar_luego(destino: NodeRef<html::P>) {
    set_timeout(
        move || {
            if let Some(Some(el)) = destino.try_get_untracked() {
                let _ = el.focus();
            }
        },
        Duration::ZERO,
    );
}

/// Lo que va a pasar, en orden, con el tiempo que toma (suman los 4 minutos que promete Celia).
const PASOS: [(&str, &str, &str); 3] = [
    (
        "Me cuentas cómo trabajas",
        "Cinco preguntas cortas, puedes saltar las que quieras",
        "2 min",
    ),
    (
        "Miro dónde vive tu información",
        "Correos, archivos, chats y reuniones que Laura ya conectó",
        "1 min",
    ),
    (
        "Te muestro lo que tu equipo ya sabe y tú no",
        "Tres hallazgos con sus fuentes",
        "1 min",
    ),
];

/// Ruta de "Seguir donde quedaste". Con la entrevista a medias vuelve a /entrevista (que arranca
/// limpia, no guarda el paso); en cualquier otro caso con avance va a /inicio.
fn ruta_para_seguir(sesion: &Sesion) -> &'static str {
    if !sesion.respuestas.is_empty() && !sesion.entrevista_completa() {
        return RUTA_ENTREVISTA;
    }
    RUTA_INICIO
}

/// "lunes 23 de noviembre" con la primera letra en mayúscula.
fn fecha_con_mayuscula(fecha: Fecha) -> String {
    let texto = fecha.texto_largo();
    let mut letras = texto.chars();
    match letras.next() {
        Some(primera) => primera.to_uppercase().chain(letras).collect(),
        None => texto,
    }
}

#[component]
pub fn Bienvenida() -> impl IntoView {
    let fuentes = FUENTES_DE_LAURA
        .iter()
        .map(|f| view! { <ChipFuente cita=cita_de_fuente(*f) /> })
        .collect_view();
    let pasos = PASOS
        .iter()
        .map(|(titulo, detalle, tiempo)| {
            view! {
                <Fila titulo=titulo.to_string() subtitulo=detalle.to_string()>
                    <span class="mono texto-3">{*tiempo}</span>
                </Fila>
            }
        })
        .collect_view();
    let estado = EstadoApp::usar();
    let navegar = use_navigate();
    // Se lee una sola vez al montar: al pulsar "Empezar de nuevo" la sesión se borra y la tarjeta
    // no debe cambiar de forma antes de que el router termine de navegar.
    let previa = estado.sesion_sin_seguir();
    let ruta_seguir = ruta_para_seguir(&previa);
    let hay_avance = previa.tiene_avance();
    let confirmando = RwSignal::new(false);
    let aviso = RwSignal::new(String::new());
    let pregunta_ref = NodeRef::<html::P>::new();
    let aviso_ref = NodeRef::<html::P>::new();
    let fila_reinicio = NodeRef::<html::Div>::new();
    let pedir_confirmacion = Callback::new(move |_| {
        // Sin el aviso viejo de "Sigues donde estabas" junto a la pregunta de borrar.
        aviso.set(String::new());
        confirmando.set(true);
        enfocar_luego(pregunta_ref);
    });
    let cancelar_reinicio = Callback::new(move |_| {
        confirmando.set(false);
        aviso.set(AVISO_REINICIO_CANCELADO.to_string());
        enfocar_luego(aviso_ref);
    });
    // Escape se escucha en la ventana mientras se confirma: el foco puede estar en cualquier parte.
    let escucha = StoredValue::new_local(None::<WindowListenerHandle>);
    let quitar_escucha = move || {
        if let Some(handle) = escucha.try_update_value(|h| h.take()).flatten() {
            handle.remove();
        }
    };
    Effect::new(move |_| {
        quitar_escucha();
        if !confirmando.get() {
            return;
        }
        let handle = window_event_listener(leptos::ev::keydown, move |e| {
            if cierra_la_confirmacion(&e.key(), confirmando.get_untracked()) {
                e.prevent_default();
                confirmando.set(false);
                aviso.set(AVISO_REINICIO_CANCELADO.to_string());
                enfocar_boton_luego(fila_reinicio);
            }
        });
        escucha.set_value(Some(handle));
    });
    on_cleanup(quitar_escucha);
    // El reinicio total solo ocurre aquí, después de confirmar.
    let empezar_de_nuevo = Callback::new(move |_| {
        estado.reiniciar_sesion();
        navegar(RUTA_ENTREVISTA, Default::default());
    });
    let empezar = move |_| estado.reiniciar_sesion();
    let acciones = if hay_avance {
        view! {
            <p class="texto-2">
                "Ya empezaste tu espacio en este navegador. Puedes seguir o armarlo otra vez."
            </p>
            {move || {
                if confirmando.get() {
                    view! {
                        <div
                            class="pila"
                            role="group"
                            aria-label="Confirmar reinicio"
                        >
                            <p class="texto" tabindex="-1" style=SIN_ARO node_ref=pregunta_ref>
                                {PREGUNTA_REINICIO}
                            </p>
                            <div class="fila-h">
                                <Boton
                                    texto=BOTON_CONFIRMAR_REINICIO.to_string()
                                    variante=Variante::Secundario
                                    al_hacer_clic=empezar_de_nuevo
                                />
                                <Boton
                                    texto=BOTON_CANCELAR_REINICIO.to_string()
                                    variante=Variante::Fantasma
                                    al_hacer_clic=cancelar_reinicio
                                />
                            </div>
                        </div>
                    }
                        .into_any()
                } else {
                    view! {
                        <div class="fila-h" node_ref=fila_reinicio>
                            <A href=ruta_seguir attr:class="boton boton-primario">
                                "Seguir donde quedaste"
                            </A>
                            <Boton
                                texto="Empezar de nuevo".to_string()
                                variante=Variante::Secundario
                                al_hacer_clic=pedir_confirmacion
                            />
                        </div>
                    }
                        .into_any()
                }
            }}
            <p
                class="texto-3"
                role="status"
                aria-live="polite"
                tabindex="-1"
                style=SIN_ARO
                node_ref=aviso_ref
            >
                {move || aviso.get()}
            </p>
            {move || {
                pie_del_reinicio_visible(confirmando.get())
                    .then(|| {
                        view! {
                            <p class="texto-3">
                                "Empezar de nuevo borra tus respuestas y decisiones."
                            </p>
                        }
                    })
            }}
        }
        .into_any()
    } else {
        view! {
            <div class="fila-h">
                <A href=RUTA_ENTREVISTA attr:class="boton boton-primario" on:click=empezar>
                    "Empezar"
                </A>
                <span class="texto-3">"Toma unos 4 minutos"</span>
            </div>
        }
        .into_any()
    };
    view! {
        <Title text="Bienvenida · Mycelium" />
        <AppShell>
            <Encabezado
                etiqueta=fecha_con_mayuscula(HOY)
                titulo="Buenas tardes, Sofía.".to_string()
                bajada="En 4 minutos armamos tu espacio de ventas y te muestro lo que tu equipo ya sabe y tú no."
                    .to_string()
            />
            <div class="dos-columnas">
                <Tarjeta>
                    <div class="fila-h">
                        <Avatar nombre="Celia".to_string() agente=true tamano=TamanoAvatar::Grande />
                        <div>
                            <h2 class="titulo-s">"Celia"</h2>
                            <p class="texto-3">"Jefa de gabinete de Mycelium"</p>
                        </div>
                    </div>
                    <p class="texto">
                        "Soy Celia. Laura ya conectó el cerebro de Andina Alimentos y me pidió que te ayude a montar el de ventas."
                    </p>
                    <p class="texto-2">
                        "Solo leo lo que Laura conectó y dejo borradores. Nada sale sin tu sí."
                    </p>
                    {acciones}
                </Tarjeta>
                <Tarjeta titulo="Así va a ir".to_string()>
                    <div>{pasos}</div>
                </Tarjeta>
            </div>
            <Tarjeta titulo="Lo que Laura ya conectó".to_string()>
                <p class="texto-2">
                    "Por aquí empiezo. Tú me dices cuáles usas de verdad."
                </p>
                <div class="fuentes">{fuentes}</div>
            </Tarjeta>
        </AppShell>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RAYA: char = '\u{2014}';

    fn respuesta(pregunta: u8) -> crate::estado::RespuestaEntrevista {
        crate::estado::RespuestaEntrevista {
            pregunta,
            texto: "x".to_string(),
        }
    }

    #[test]
    fn seguir_va_a_inicio_con_la_entrevista_terminada_o_sin_tocar() {
        let completa = Sesion {
            respuestas: (1..=5).map(respuesta).collect(),
            ..Sesion::inicial()
        };
        assert_eq!(ruta_para_seguir(&completa), "/inicio");
        let solo_reglas = Sesion {
            acciones_aprobadas: vec!["a".to_string()],
            ..Sesion::inicial()
        };
        assert_eq!(ruta_para_seguir(&solo_reglas), "/inicio");
    }

    #[test]
    fn seguir_con_la_entrevista_a_medias_vuelve_a_la_entrevista() {
        let a_medias = Sesion {
            respuestas: (1..=3).map(respuesta).collect(),
            ..Sesion::inicial()
        };
        assert_eq!(ruta_para_seguir(&a_medias), "/entrevista");
    }

    #[test]
    fn los_textos_de_las_dos_opciones_no_tienen_raya_larga() {
        let fuente = include_str!("bienvenida.rs");
        let sin_pruebas = fuente.split("#[cfg(test)]").next().unwrap_or_default();
        assert!(!sin_pruebas.contains(RAYA));
    }

    #[test]
    fn la_fecha_de_hoy_empieza_en_mayuscula() {
        assert_eq!(fecha_con_mayuscula(HOY), "Lunes 23 de noviembre");
    }

    #[test]
    fn los_pasos_suman_cuatro_minutos_y_no_tienen_raya_larga() {
        let minutos: u32 = PASOS
            .iter()
            .map(|(_, _, t)| t.split_whitespace().next().unwrap().parse::<u32>().unwrap())
            .sum();
        assert_eq!(minutos, 4);
        for (a, b, c) in PASOS {
            assert!(!a.contains(RAYA) && !b.contains(RAYA) && !c.contains(RAYA));
        }
    }
}

#[cfg(test)]
mod pruebas_a22 {
    use super::*;

    #[test]
    fn la_confirmacion_pregunta_con_signos_y_ofrece_dos_salidas() {
        assert_eq!(PREGUNTA_REINICIO, "¿Borrar tus respuestas y decisiones?");
        assert_eq!(BOTON_CONFIRMAR_REINICIO, "Sí, empezar de nuevo");
        assert_eq!(BOTON_CANCELAR_REINICIO, "Cancelar");
        assert!(AVISO_REINICIO_CANCELADO.contains("se quedan"));
    }

    #[test]
    fn los_textos_de_la_confirmacion_no_tienen_raya_larga() {
        for t in [
            PREGUNTA_REINICIO,
            BOTON_CONFIRMAR_REINICIO,
            BOTON_CANCELAR_REINICIO,
            AVISO_REINICIO_CANCELADO,
        ] {
            assert!(!t.contains('\u{2014}'), "raya larga en: {t}");
        }
    }

    #[test]
    fn solo_escape_cierra_la_confirmacion_y_solo_si_esta_abierta() {
        assert!(cierra_la_confirmacion("Escape", true));
        assert!(!cierra_la_confirmacion("Escape", false));
        assert!(!cierra_la_confirmacion("Enter", true));
        assert!(!cierra_la_confirmacion("a", true));
    }

    #[test]
    fn escape_se_escucha_en_la_ventana_y_el_oyente_se_quita() {
        let fuente = include_str!("bienvenida.rs");
        let sin_pruebas = fuente.split("#[cfg(test)]").next().unwrap_or_default();
        assert!(sin_pruebas.contains("window_event_listener(leptos::ev::keydown"));
        assert!(sin_pruebas.contains(".remove()"));
        assert!(!sin_pruebas.contains("on:keydown=al_teclear"));
    }

    #[test]
    fn el_pie_del_reinicio_se_oculta_mientras_se_confirma() {
        assert!(pie_del_reinicio_visible(false));
        assert!(!pie_del_reinicio_visible(true));
    }

    #[test]
    fn el_reinicio_total_solo_se_ejecuta_en_el_callback_de_confirmar() {
        let fuente = include_str!("bienvenida.rs");
        let sin_pruebas = fuente.split("#[cfg(test)]").next().unwrap_or_default();
        assert_eq!(sin_pruebas.matches("estado.reiniciar_sesion()").count(), 2);
        let pide = sin_pruebas
            .split("let pedir_confirmacion")
            .nth(1)
            .and_then(|r| r.split("});").next())
            .unwrap_or_default();
        assert!(!pide.contains("reiniciar_sesion"));
    }
}
