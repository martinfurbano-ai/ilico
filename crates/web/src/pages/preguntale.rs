//! /preguntale?q=...: preguntar al cerebro en lenguaje natural. Cada respuesta trae sus citas
//! ("De dónde salió"); si el cerebro no sabe, lo dice con el texto de CONCEPTO y ofrece
//! preguntarle a Morel. Nunca inventa.

use std::time::Duration;

use leptos::{html, prelude::*};
use leptos_router::components::A;
use leptos_router::hooks::{use_navigate, use_query_map};
use memoria::fecha::HOY;
use memoria::model::{Accion, Respuesta, Tono};
use memoria::motor;

use super::inicio::{Aprobacion, AvisoAccion, FilaAccion, PanelDeAccion};
use crate::components::{
    ALTO_TACTIL, AppShell, Avatar, DeDondeSalio, Encabezado, Estado, Pensando, Tarjeta,
};

const RUTA: &str = "/preguntale";
/// Texto exacto de CONCEPTO v2 cuando el cerebro no encuentra la respuesta.
const NO_SABE: &str = "No encuentro eso en el cerebro de Andina Alimentos, así que no te voy a inventar una respuesta. Busqué en 12.480 correos, 1.204 archivos y 186 reuniones.";
/// A quién se deriva si el motor no dice otro nombre.
const DERIVAR_POR_DEFECTO: &str = "Morel";
/// El motor responde al instante; esta pausa deja ver que alguien busca, sin hacer esperar.
const PAUSA_PENSANDO: Duration = Duration::from_millis(900);
/// Respaldo si el motor no entrega sugerencias (las siete de CONCEPTO v2).
const SUGERENCIAS_RESPALDO: [&str; 7] = [
    "¿Cuánto nos debe Café Altura?",
    "¿Qué decidimos sobre el precio del café?",
    "¿Cómo va Hotel Casa Verde?",
    "¿Cuál es el precio del dólar mañana?",
    "¿Qué clientes no han respondido?",
    "¿Dónde está la lista de precios?",
    "¿Quién lleva las entregas?",
];

// ---------------------------------------------------------------------------
// Lógica pura (con pruebas nativas)
// ---------------------------------------------------------------------------

/// La pregunta de la URL: sin espacios sobrantes y sin nada si viene vacía.
fn pregunta_de(q: Option<String>) -> Option<String> {
    q.map(|t| t.trim().to_string()).filter(|t| !t.is_empty())
}

/// Ruta de Pregúntale con la pregunta ya codificada (el codificador se inyecta para probarla).
fn ruta_pregunta(texto: &str, codificar: fn(&str) -> String) -> String {
    let limpia = texto.trim();
    if limpia.is_empty() {
        return RUTA.to_string();
    }
    format!("{RUTA}?q={}", codificar(limpia))
}

fn codificar_uri(texto: &str) -> String {
    String::from(js_sys::encode_uri_component(texto))
}

/// Las sugerencias del motor; si no hay, las de respaldo.
fn sugerencias(del_motor: Vec<String>) -> Vec<String> {
    if !del_motor.is_empty() {
        return del_motor;
    }
    SUGERENCIAS_RESPALDO.iter().map(|s| s.to_string()).collect()
}

/// Letras y números en minúscula: sirve para comparar preguntas sin fijarse en signos.
fn clave(texto: &str) -> String {
    texto
        .chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

/// Las sugerencias sin la pregunta que ya se hizo.
fn otras_sugerencias(todas: &[String], actual: &str) -> Vec<String> {
    let actual = clave(actual);
    todas
        .iter()
        .filter(|s| clave(s) != actual)
        .cloned()
        .collect()
}

/// Texto del botón de derivar: corto, para que quepa en un teléfono.
fn etiqueta_derivacion(honguito: &str, derivada: bool) -> String {
    if derivada {
        format!("{honguito} tiene tu pregunta")
    } else {
        format!("Pedírselo a {honguito}")
    }
}

/// Línea que presenta al honguito antes del botón, porque no está en "Tu equipo".
fn presentacion_derivacion(honguito: &str) -> String {
    format!("{honguito} es el honguito de investigación: busca fuera de Andina y cita cada fuente.")
}

/// Aviso que sale al pedirle la pregunta al honguito. No repite lo que ya dice el botón ni el nombre.
fn aviso_derivacion() -> &'static str {
    "Busca fuera de Andina y te responde con sus fuentes. Mientras, puedes preguntar otra cosa."
}

/// A quién se deriva lo que el cerebro no sabe.
fn honguito_de_derivacion(r: &Respuesta) -> String {
    r.derivar_a
        .clone()
        .filter(|n| !n.trim().is_empty())
        .unwrap_or_else(|| DERIVAR_POR_DEFECTO.to_string())
}

/// Título de la lista de borradores que acompaña a una respuesta.
fn titulo_acciones(acciones: &[Accion]) -> String {
    let primero = acciones.first().map(|a| a.agente.as_str());
    match primero {
        Some(agente) if acciones.iter().all(|a| a.agente == agente) => {
            format!("Lo que {agente} dejó listo")
        }
        _ => "Lo que dejaron listo tus honguitos".to_string(),
    }
}

/// Ayuda bajo el formulario mientras el campo está vacío.
const TEXTO_AYUDA_VACIO: &str = "Escribe algo para preguntar.";

/// La ayuda que se muestra bajo el formulario: solo con el campo vacío (o con puros espacios).
fn ayuda_campo_vacio(texto: &str) -> Option<&'static str> {
    texto.trim().is_empty().then_some(TEXTO_AYUDA_VACIO)
}

/// Qué pasa al enviar el formulario: nada que preguntar (campo vacío) o la pregunta limpia.
#[derive(Clone, Debug, PartialEq)]
enum Envio {
    Vacio,
    Pregunta(String),
}

fn evaluar_envio(texto: &str) -> Envio {
    match pregunta_de(Some(texto.to_string())) {
        Some(pregunta) => Envio::Pregunta(pregunta),
        None => Envio::Vacio,
    }
}

/// Clases de la línea de ayuda: con alerta se resalta (la define el coordinador en main.css).
fn clase_ayuda(alerta: bool) -> &'static str {
    if alerta {
        "texto-3 ayuda-alerta"
    } else {
        "texto-3"
    }
}

/// La alerta solo vale mientras el campo siga vacío: al escribir se quita sola.
fn alerta_vigente(alerta: bool, texto: &str) -> bool {
    alerta && texto.trim().is_empty()
}

/// Cada pregunta nueva (formulario, sugerencia o barra de arriba) apaga la alerta de la ayuda.
fn alerta_tras_preguntar(_previa: bool) -> bool {
    false
}

/// Qué queda escrito en el campo cuando cambia la pregunta de la URL: nada. La pregunta ya está
/// en el hilo, venga del formulario, de una sugerencia o de la barra de arriba.
fn campo_tras_preguntar() -> String {
    String::new()
}

/// La ayuda bajo el formulario. Con la alerta activa (Enter o toque con el campo vacío) siempre
/// sale. Sin alerta, solo con el campo vacío y la pantalla en reposo: bajo una pregunta o una
/// respuesta el campo vacío es lo normal y la ayuda parecería un error.
fn ayuda_a_mostrar(texto: &str, alerta: bool, en_reposo: bool) -> Option<&'static str> {
    if alerta_vigente(alerta, texto) || en_reposo {
        return ayuda_campo_vacio(texto);
    }
    None
}

/// Frase con la que el motor manda a Permisos cuando falta el sí de otra área.
const PIDE_PERMISOS: &str = "en Permisos";

/// ¿La respuesta pide el sí de alguien en Permisos? Entonces se muestra el botón que lleva allá.
fn pide_permisos(r: &Respuesta) -> bool {
    r.cuerpo.contains(PIDE_PERMISOS)
}

/// En qué punto está la pantalla.
#[derive(Clone, Debug, PartialEq)]
enum Fase {
    /// Sin pregunta: caja y sugerencias.
    Reposo,
    /// Buscando la respuesta a esta pregunta.
    Pensando(String),
    /// Ya hay respuesta.
    Lista(Box<Respuesta>),
}

// ---------------------------------------------------------------------------
// Piezas de la pantalla
// ---------------------------------------------------------------------------

/// Preguntas que se pueden tocar. Cada una lleva a /preguntale?q=...
#[component]
fn Sugerencias(
    titulo: &'static str,
    lista: Vec<String>,
    al_elegir: Callback<String>,
) -> impl IntoView {
    if lista.is_empty() {
        return ().into_any();
    }
    let botones = lista
        .into_iter()
        .map(|pregunta| {
            let al_tocar = pregunta.clone();
            view! {
                <button
                    type="button"
                    class="opcion"
                    style="min-height: 44px"
                    on:click=move |_| al_elegir.run(al_tocar.clone())
                >
                    {pregunta}
                </button>
            }
        })
        .collect_view();
    view! {
        <div class="pila">
            <span class="etiqueta">{titulo}</span>
            <div class="opciones">{botones}</div>
        </div>
    }
    .into_any()
}

/// Respuesta del cerebro: cuerpo, puntos, borradores listos y de dónde salió.
#[component]
fn RespuestaCerebro(r: Respuesta, ap: Aprobacion) -> impl IntoView {
    let titulo = Some(r.titulo.clone()).filter(|t| !t.trim().is_empty());
    let items = (!r.items.is_empty()).then(|| {
        let filas = r
            .items
            .iter()
            .map(|i| view! { <li class="tarjeta-plana texto">{i.clone()}</li> })
            .collect_view();
        view! { <ul class="pila" style="list-style: none; padding: 0; margin: 0">{filas}</ul> }
    });
    let ir_a_permisos = pide_permisos(&r).then(|| {
        view! {
            <div class="fila-h">
                <A href="/permisos" attr:class="boton boton-primario">
                    "Ir a Permisos"
                </A>
            </div>
        }
    });
    let acciones = (!r.acciones.is_empty()).then(|| {
        let encabezado = titulo_acciones(&r.acciones);
        let filas = r
            .acciones
            .iter()
            .cloned()
            .map(|a| view! { <FilaAccion accion=a ap=ap /> })
            .collect_view();
        view! {
            <div class="pila">
                <h3 class="titulo-s">{encabezado}</h3>
                <AvisoAccion ap=ap />
                <div>{filas}</div>
            </div>
        }
    });
    view! {
        <Tarjeta titulo=titulo.unwrap_or_else(|| "Respuesta".to_string())>
            <div class="fila-h">
                <Avatar nombre="Celia".to_string() agente=true />
                <span class="texto-3">"Celia, con lo que hay en el cerebro"</span>
            </div>
            <p class="texto" style="white-space: pre-line">{r.cuerpo.clone()}</p>
            {ir_a_permisos}
            {items}
            {acciones}
            <DeDondeSalio citas=r.fuentes.clone() />
        </Tarjeta>
    }
}

/// Cuando el cerebro no sabe: el texto de CONCEPTO y el botón para preguntarle a otro honguito.
#[component]
fn SinRespuesta(honguito: String, derivada: RwSignal<bool>) -> impl IntoView {
    let etiqueta = {
        let honguito = honguito.clone();
        Signal::derive(move || etiqueta_derivacion(&honguito, derivada.get()))
    };
    let presentacion = presentacion_derivacion(&honguito);
    let aviso = move || {
        derivada
            .get()
            .then(|| view! { <p class="tarjeta-plana texto-2">{aviso_derivacion()}</p> })
    };
    view! {
        <Tarjeta>
            <Estado texto="Esto no está en el cerebro".to_string() tono=Tono::Atencion />
            <p class="texto">{NO_SABE}</p>
            <Show when=move || !derivada.get()>
                <p class="texto-2">{presentacion.clone()}</p>
            </Show>
            <div class="fila-h">
                // aria-disabled en vez del atributo que apaga el botón: apagarlo en pleno clic suelta el foco al body.
                <button
                    type="button"
                    class="boton boton-primario"
                    style=ALTO_TACTIL
                    aria-disabled=move || derivada.get().then_some("true")
                    on:click=move |_| derivada.set(true)
                >
                    {move || etiqueta.get()}
                </button>
            </div>
            // El contenedor de la respuesta ya es una región viva: el aviso se anuncia solo, sin otra.
            {aviso}
        </Tarjeta>
    }
}

// ---------------------------------------------------------------------------
// Pantalla
// ---------------------------------------------------------------------------

#[component]
pub fn Preguntale() -> impl IntoView {
    let ap = Aprobacion::nueva();
    let estado = ap.estado;
    let query = use_query_map();
    let navegar = use_navigate();
    let consulta = Memo::new(move |_| pregunta_de(query.read().get("q")));
    let reintento = RwSignal::new(0u32);
    let texto = RwSignal::new(String::new());
    let fase = RwSignal::new(Fase::Reposo);
    let derivada = RwSignal::new(false);
    // La ayuda se resalta si se intentó enviar con el campo vacío.
    let alerta = RwSignal::new(false);
    let campo_ref = NodeRef::<html::Input>::new();
    let todas = sugerencias(motor::preguntas_sugeridas());

    // Cada pregunta nueva en la URL (o repetida) arranca una búsqueda con su pausa.
    // La pausa se cancela si cambia la pregunta o se sale de la pantalla.
    Effect::new(move |_| {
        reintento.track();
        derivada.set(false);
        alerta.set(alerta_tras_preguntar(alerta.get_untracked()));
        ap.aviso.set(None);
        let Some(pregunta) = consulta.get() else {
            texto.set(String::new());
            fase.set(Fase::Reposo);
            return;
        };
        texto.set(campo_tras_preguntar());
        fase.set(Fase::Pensando(pregunta.clone()));
        let listo = set_timeout_with_handle(
            move || {
                // Lee las reglas al responder: lo que Martín aprobó en Permisos decide qué se muestra.
                let r = estado.corpus.with_value(|c| {
                    estado
                        .reglas
                        .with_untracked(|reglas| motor::preguntar(c, &pregunta, HOY, reglas))
                });
                fase.set(Fase::Lista(Box::new(r)));
            },
            PAUSA_PENSANDO,
        );
        if let Ok(pausa) = listo {
            on_cleanup(move || pausa.clear());
        }
    });

    let preguntar = Callback::new(move |t: String| {
        let Some(pregunta) = pregunta_de(Some(t.clone())) else {
            return;
        };
        if consulta.get_untracked().as_deref() == Some(pregunta.as_str()) {
            reintento.update(|n| *n += 1);
            return;
        }
        navegar(&ruta_pregunta(&t, codificar_uri), Default::default());
    });
    let al_enviar = move |e: leptos::ev::SubmitEvent| {
        e.prevent_default();
        let Envio::Pregunta(pregunta) = evaluar_envio(&texto.get_untracked()) else {
            alerta.set(true);
            return;
        };
        alerta.set(false);
        texto.set(campo_tras_preguntar());
        preguntar.run(pregunta);
        if let Some(campo) = campo_ref.get_untracked() {
            let _ = campo.focus();
        }
    };
    // Con el botón apagado el navegador ignora Enter: se atiende aquí para avisar qué falta.
    let al_teclear = move |e: leptos::ev::KeyboardEvent| {
        if e.key() == "Enter" && evaluar_envio(&texto.get_untracked()) == Envio::Vacio {
            e.prevent_default();
            alerta.set(true);
        }
    };
    let vacio = Signal::derive(move || texto.with(|t| t.trim().is_empty()));
    let en_reposo = Signal::derive(move || matches!(fase.get(), Fase::Reposo));
    let ayuda =
        Signal::derive(move || texto.with(|t| ayuda_a_mostrar(t, alerta.get(), en_reposo.get())));
    let ocupado = move || matches!(fase.get(), Fase::Pensando(_)).then_some("true");

    let contenido = {
        let todas = todas.clone();
        move || match fase.get() {
            Fase::Reposo => {
                let lista = todas.clone();
                view! {
                <Tarjeta titulo="¿Qué quieres saber?".to_string()>
                    <p class="texto-2">
                        "Pregunta con tus palabras. Busco en Gmail, Drive, WhatsApp, Slack, Calendar y tus reuniones, y te digo de dónde salió cada dato. Si no lo sé, no lo invento."
                    </p>
                    <Sugerencias titulo="Prueba con" lista=lista al_elegir=preguntar />
                </Tarjeta>
            }
            .into_any()
            }
            Fase::Pensando(pregunta) => view! {
                <div class="chat">
                    <p class="burbuja burbuja-yo">{pregunta}</p>
                    <Pensando texto="Buscando en el cerebro de Andina".to_string() />
                </div>
            }
            .into_any(),
            Fase::Lista(r) => {
                let otras = otras_sugerencias(&todas, &r.pregunta);
                let honguito = honguito_de_derivacion(&r);
                let sabe = r.sabe;
                let pregunta = r.pregunta.clone();
                view! {
                    <div class="chat">
                        <p class="burbuja burbuja-yo">{pregunta}</p>
                    </div>
                    {if sabe {
                        view! { <RespuestaCerebro r=*r ap=ap /> }.into_any()
                    } else {
                        view! { <SinRespuesta honguito=honguito derivada=derivada /> }.into_any()
                    }}
                    <Sugerencias titulo="Otras preguntas" lista=otras al_elegir=preguntar />
                }
                .into_any()
            }
        }
    };

    view! {
        <AppShell>
            <Encabezado
                etiqueta="Pregúntale".to_string()
                titulo="Pregúntale a tu cerebro".to_string()
                bajada="Escribe como le hablarías a un compañero. Respondo solo con lo que hay en el cerebro de Andina y te muestro de dónde salió."
                    .to_string()
            />
            <form class="entrada" on:submit=al_enviar>
                <input
                    type="text"
                    name="pregunta"
                    autocomplete="off"
                    enterkeyhint="send"
                    aria-label="Tu pregunta"
                    aria-describedby=move || ayuda.get().map(|_| "ayuda-pregunta")
                    placeholder="Escribe tu pregunta"
                    node_ref=campo_ref
                    prop:value=move || texto.get()
                    on:input=move |e| {
                        alerta.set(false);
                        texto.set(event_target_value(&e));
                    }
                    on:keydown=al_teclear
                />
                // aria-disabled en vez de disabled: en táctil un botón apagado no recibe el toque y no avisa.
                <button
                    type="submit"
                    class="boton boton-primario"
                    aria-disabled=move || vacio.get().then_some("true")
                >
                    "Preguntar"
                </button>
            </form>
            {move || {
                let clase = clase_ayuda(texto.with(|t| alerta_vigente(alerta.get(), t)));
                ayuda
                    .get()
                    .map(|a| view! {
                        <p class=clase id="ayuda-pregunta" role="status">
                            {a}
                        </p>
                    })
            }}
            <div class="pila" aria-live="polite" aria-busy=ocupado>
                {contenido}
            </div>
            <PanelDeAccion ap=ap />
        </AppShell>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use memoria::corpus::andina;
    use memoria::model::TipoAccion;
    use memoria::permisos::{aprobar, reglas_propuestas};

    fn codificar_falso(t: &str) -> String {
        t.replace(' ', "%20")
    }

    fn accion(agente: &str) -> Accion {
        Accion {
            id: "a".to_string(),
            tipo: TipoAccion::BorradorCorreo,
            agente: agente.to_string(),
            para: "Paula".to_string(),
            asunto: "Asunto".to_string(),
            cuerpo: "Cuerpo".to_string(),
            fuentes: Vec::new(),
            requiere_si_de: None,
        }
    }

    #[test]
    fn sin_q_o_con_q_en_blanco_no_hay_pregunta() {
        assert_eq!(pregunta_de(None), None);
        assert_eq!(pregunta_de(Some(String::new())), None);
        assert_eq!(pregunta_de(Some("   ".to_string())), None);
        assert_eq!(
            pregunta_de(Some("  ¿Hola?  ".to_string())),
            Some("¿Hola?".to_string())
        );
    }

    #[test]
    fn la_ruta_lleva_la_pregunta_codificada() {
        assert_eq!(ruta_pregunta("", codificar_falso), "/preguntale");
        assert_eq!(ruta_pregunta("   ", codificar_falso), "/preguntale");
        assert_eq!(
            ruta_pregunta(" cuánto debe Altura ", codificar_falso),
            "/preguntale?q=cuánto%20debe%20Altura"
        );
    }

    #[test]
    fn sin_sugerencias_del_motor_usa_las_siete_de_respaldo() {
        let respaldo = sugerencias(Vec::new());
        assert_eq!(respaldo.len(), 7);
        assert!(respaldo.iter().any(|s| s.contains("precio del dólar")));
        let propias = vec!["¿Una sola?".to_string()];
        assert_eq!(sugerencias(propias.clone()), propias);
    }

    #[test]
    fn las_sugerencias_del_motor_y_el_respaldo_coinciden() {
        assert_eq!(sugerencias(Vec::new()), motor::preguntas_sugeridas());
    }

    #[test]
    fn otras_sugerencias_quita_la_pregunta_actual_sin_importar_mayusculas_ni_signos() {
        let todas = sugerencias(Vec::new());
        let otras = otras_sugerencias(&todas, "  ¿cuánto nos debe café altura? ");
        assert_eq!(otras.len(), 6);
        assert!(
            !otras
                .iter()
                .any(|s| s.contains("Café Altura?") && s.contains("debe"))
        );
        assert_eq!(otras_sugerencias(&todas, "otra cosa").len(), 7);
    }

    #[test]
    fn el_texto_de_no_se_es_el_de_concepto_y_el_del_motor() {
        assert_eq!(
            NO_SABE,
            "No encuentro eso en el cerebro de Andina Alimentos, así que no te voy a inventar una respuesta. Busqué en 12.480 correos, 1.204 archivos y 186 reuniones."
        );
        let c = andina();
        let r = motor::preguntar(&c, "¿Cuál es el precio del dólar mañana?", HOY, &[]);
        assert!(!r.sabe);
        assert_eq!(r.cuerpo, NO_SABE);
        assert_eq!(honguito_de_derivacion(&r), "Morel");
    }

    #[test]
    fn el_boton_de_derivar_explica_quien_es_el_honguito() {
        let antes = etiqueta_derivacion("Morel", false);
        assert_eq!(antes, "Pedírselo a Morel");
        // La etiqueta cabe en un botón de teléfono; quién es Morel lo dice la línea de arriba.
        assert!(antes.chars().count() <= 24);
        let presentacion = presentacion_derivacion("Morel");
        assert!(presentacion.starts_with("Morel es el honguito de investigación"));
        assert!(presentacion.contains("fuera de Andina"));
        assert!(!antes.contains("Preguntarle a"));
        assert_eq!(
            etiqueta_derivacion("Morel", true),
            "Morel tiene tu pregunta"
        );
    }

    #[test]
    fn el_aviso_de_derivar_no_repite_el_boton_ni_la_presentacion() {
        let aviso = aviso_derivacion();
        assert_eq!(
            aviso,
            "Busca fuera de Andina y te responde con sus fuentes. Mientras, puedes preguntar otra cosa."
        );
        assert!(!aviso.contains("tiene tu pregunta"));
        assert!(!aviso.contains("Morel"));
        assert!(!aviso.contains('\u{2014}'));
    }

    /// El código de `SinRespuesta`, sin las pruebas.
    fn codigo_de_sin_respuesta() -> &'static str {
        let fuente = include_str!("preguntale.rs");
        let sin_pruebas = fuente.split("#[cfg(test)]").next().unwrap_or_default();
        let desde = sin_pruebas.find("fn SinRespuesta").unwrap_or_default();
        let hasta = sin_pruebas[desde..]
            .find("// ----")
            .map_or(sin_pruebas.len(), |n| desde + n);
        &sin_pruebas[desde..hasta]
    }

    #[test]
    fn el_boton_de_derivar_no_se_apaga_con_disabled_para_no_perder_el_foco() {
        let codigo = codigo_de_sin_respuesta();
        assert!(codigo.contains("aria-disabled"), "falta aria-disabled");
        assert!(!codigo.contains(" disabled=") && !codigo.contains("deshabilitado="));
    }

    #[test]
    fn el_aviso_de_derivar_no_es_una_region_viva_dentro_de_otra() {
        // El contenedor de la respuesta ya es aria-live: aquí no se anida otra region.
        let codigo = codigo_de_sin_respuesta();
        assert!(!codigo.contains("role=\"status\""), "role=status anidado");
        assert!(!codigo.contains("aria-live"), "aria-live anidado");
        let fuente = include_str!("preguntale.rs");
        let sin_pruebas = fuente.split("#[cfg(test)]").next().unwrap_or_default();
        assert!(sin_pruebas.contains("class=\"pila\" aria-live=\"polite\""));
    }

    #[test]
    fn la_derivacion_usa_el_nombre_del_motor_y_por_defecto_morel() {
        let mut r = motor::preguntar(&andina(), "¿Cuál es el precio del dólar mañana?", HOY, &[]);
        r.derivar_a = Some("Spore".to_string());
        assert_eq!(honguito_de_derivacion(&r), "Spore");
        r.derivar_a = None;
        assert_eq!(honguito_de_derivacion(&r), "Morel");
    }

    #[test]
    fn el_titulo_de_las_acciones_nombra_al_honguito_si_es_uno_solo() {
        assert_eq!(
            titulo_acciones(&[accion("Truffle"), accion("Truffle")]),
            "Lo que Truffle dejó listo"
        );
        assert_eq!(
            titulo_acciones(&[accion("Truffle"), accion("Reishi")]),
            "Lo que dejaron listo tus honguitos"
        );
    }

    #[test]
    fn cada_sugerida_se_responde_con_fuente_o_con_el_texto_de_no_se() {
        let c = andina();
        let reglas = aprobar(&reglas_propuestas(), "fin-ventas-cartera");
        for p in sugerencias(motor::preguntas_sugeridas()) {
            let r = motor::preguntar(&c, &p, HOY, &reglas);
            if r.sabe {
                assert!(!r.fuentes.is_empty(), "{p} sin fuentes");
                assert!(!r.cuerpo.is_empty(), "{p}");
            } else {
                assert_eq!(r.cuerpo, NO_SABE, "{p}");
            }
        }
    }

    #[test]
    fn sin_permiso_la_deuda_se_explica_y_con_permiso_se_responde() {
        let c = andina();
        let p = "¿Cuánto nos debe Café Altura?";
        let sin = motor::preguntar(&c, p, HOY, &reglas_propuestas());
        assert!(sin.sabe, "la pantalla debe mostrar el texto del motor");
        assert!(sin.cuerpo.contains("Pídele el sí a Martín en Permisos"));
        assert!(!sin.cuerpo.contains('$') && sin.items.is_empty());
        let con = motor::preguntar(
            &c,
            p,
            HOY,
            &aprobar(&reglas_propuestas(), "fin-ventas-cartera"),
        );
        assert!(con.cuerpo.contains("$18.400.000"));
    }

    #[test]
    fn ningun_texto_lleva_raya_larga() {
        let mut todo = String::from(NO_SABE);
        for s in sugerencias(Vec::new()) {
            todo.push_str(&s);
        }
        todo.push_str(&titulo_acciones(&[accion("Truffle")]));
        assert!(!todo.contains('\u{2014}'));
    }
}

#[cfg(test)]
mod pruebas_a15 {
    use super::*;
    use memoria::corpus::andina;
    use memoria::permisos::{aprobar, reglas_propuestas};

    const ID_CARTERA: &str = "fin-ventas-cartera";

    #[test]
    fn la_cartera_sin_permiso_pide_ir_a_permisos() {
        let reglas = reglas_propuestas();
        let r = motor::preguntar(&andina(), "¿Cuánto nos debe Café Altura?", HOY, &reglas);
        assert!(r.sabe, "el motor responde que falta el permiso");
        assert!(pide_permisos(&r), "cuerpo: {}", r.cuerpo);
    }

    #[test]
    fn con_el_permiso_aprobado_no_hay_boton() {
        let reglas = aprobar(&reglas_propuestas(), ID_CARTERA);
        let r = motor::preguntar(&andina(), "¿Cuánto nos debe Café Altura?", HOY, &reglas);
        assert!(!pide_permisos(&r), "cuerpo: {}", r.cuerpo);
    }

    #[test]
    fn una_respuesta_normal_o_un_no_se_no_mandan_a_permisos() {
        let reglas = reglas_propuestas();
        let c = andina();
        for pregunta in [
            "¿Cómo va Hotel Casa Verde?",
            "¿Cuál es el precio del dólar mañana?",
        ] {
            let r = motor::preguntar(&c, pregunta, HOY, &reglas);
            assert!(!pide_permisos(&r), "{pregunta}: {}", r.cuerpo);
        }
    }
}

#[cfg(test)]
mod pruebas_a19 {
    use super::*;

    #[test]
    fn con_el_campo_vacio_se_ofrece_la_ayuda_y_al_escribir_desaparece() {
        assert_eq!(ayuda_campo_vacio(""), Some("Escribe algo para preguntar."));
        assert_eq!(
            ayuda_campo_vacio("   "),
            Some("Escribe algo para preguntar."),
            "solo espacios cuenta como vacío"
        );
        assert_eq!(ayuda_campo_vacio("¿Cuánto nos debe Café Altura?"), None);
        assert_eq!(ayuda_campo_vacio(" a "), None);
    }

    #[test]
    fn la_ayuda_no_lleva_raya_larga() {
        assert!(!TEXTO_AYUDA_VACIO.contains('\u{2014}'));
    }
}

#[cfg(test)]
mod pruebas_a24 {
    use super::*;

    #[test]
    fn una_pregunta_nueva_apaga_la_alerta() {
        assert!(!alerta_tras_preguntar(true));
        assert!(!alerta_tras_preguntar(false));
    }

    #[test]
    fn toque_vacio_y_luego_una_sugerencia_no_deja_la_ayuda_bajo_la_respuesta() {
        // Toque en Preguntar con el campo vacío: la alerta se enciende y la ayuda sale.
        let alerta = match evaluar_envio("") {
            Envio::Vacio => true,
            Envio::Pregunta(_) => false,
        };
        assert!(alerta);
        assert!(ayuda_a_mostrar("", alerta, false).is_some());
        // Después se elige una sugerencia: la pregunta nueva apaga la alerta.
        let alerta = alerta_tras_preguntar(alerta);
        let en_reposo = false;
        assert_eq!(
            ayuda_a_mostrar(&campo_tras_preguntar(), alerta, en_reposo),
            None
        );
    }

    #[test]
    fn el_aviso_de_la_ayuda_es_una_region_de_estado_para_el_lector_de_pantalla() {
        let fuente = include_str!("preguntale.rs");
        let sin_pruebas = fuente.split("#[cfg(test)]").next().unwrap_or_default();
        let linea = sin_pruebas
            .lines()
            .find(|l| l.contains("id=\"ayuda-pregunta\""))
            .unwrap_or_default();
        assert!(
            linea.contains("role=\"status\""),
            "falta role=status: {linea}"
        );
    }
}

#[cfg(test)]
mod pruebas_a22 {
    use super::*;

    #[test]
    fn enviar_vacio_o_con_espacios_no_pregunta_y_pide_alerta() {
        assert_eq!(evaluar_envio(""), Envio::Vacio);
        assert_eq!(evaluar_envio("   \t"), Envio::Vacio);
    }

    #[test]
    fn enviar_con_texto_pregunta_sin_espacios_sobrantes() {
        assert_eq!(
            evaluar_envio("  ¿Quién lleva las entregas? "),
            Envio::Pregunta("¿Quién lleva las entregas?".to_string())
        );
    }

    #[test]
    fn la_linea_de_ayuda_lleva_la_clase_de_alerta_solo_si_corresponde() {
        assert_eq!(clase_ayuda(false), "texto-3");
        assert_eq!(clase_ayuda(true), "texto-3 ayuda-alerta");
    }

    #[test]
    fn la_alerta_se_quita_al_escribir() {
        assert!(alerta_vigente(true, ""));
        assert!(alerta_vigente(true, "  "));
        assert!(!alerta_vigente(true, "h"));
        assert!(!alerta_vigente(false, ""));
    }

    #[test]
    fn tras_cualquier_pregunta_el_campo_queda_vacio() {
        // La pregunta ya está en el hilo: ni el formulario, ni una sugerencia, ni la barra de
        // arriba dejan el texto repetido dentro del campo.
        assert_eq!(campo_tras_preguntar(), "");
    }

    #[test]
    fn la_ayuda_sale_en_reposo_con_el_campo_vacio_y_no_bajo_una_respuesta() {
        let ayuda = Some("Escribe algo para preguntar.");
        // Pantalla recién abierta: campo vacío y nada en pantalla.
        assert_eq!(ayuda_a_mostrar("", false, true), ayuda);
        // Ya hay una pregunta o una respuesta: el campo vacío es normal, no se avisa.
        assert_eq!(ayuda_a_mostrar("", false, false), None);
        // Con el campo escrito nunca hay ayuda.
        assert_eq!(ayuda_a_mostrar("hola", false, true), None);
        assert_eq!(ayuda_a_mostrar("hola", true, false), None);
    }

    #[test]
    fn la_alerta_muestra_la_ayuda_aunque_haya_respuesta_en_pantalla() {
        assert_eq!(
            ayuda_a_mostrar("", true, false),
            Some("Escribe algo para preguntar.")
        );
        assert_eq!(
            ayuda_a_mostrar("   ", true, true),
            Some("Escribe algo para preguntar.")
        );
    }
}
