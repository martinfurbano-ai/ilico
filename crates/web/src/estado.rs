//! Estado global compartido entre pantallas.
//!
//! Se crea una sola vez en `main.rs` con `EstadoApp::nuevo()` y se entrega con `provide_context`.
//! Cualquier pagina lo lee con `EstadoApp::usar()`. Todos los campos son signals, asi que el
//! struct es `Copy` y se puede mover dentro de closures sin clonar.
//!
//! Persistencia (A15, A18): las respuestas de la entrevista, las fuentes conectadas, las reglas de
//! permisos y las acciones aprobadas o descartadas se guardan en localStorage (clave `ilico.sesion.v1`) y se restauran al abrir. La forma
//! guardada es propia (no depende de los tipos de memoria) y de las reglas solo se guarda lo que
//! cambia (id, nivel y estado), asi un texto viejo nunca pisa el que propone memoria. Si el JSON
//! esta roto o es de otra version, se ignora y la sesion arranca limpia.

use std::collections::HashSet;

use leptos::prelude::*;
use memoria::corpus::andina;
use memoria::model::{Corpus, EstadoRegla, Fuente, Nivel, ReglaCompartir};
use memoria::permisos::reglas_propuestas;
use serde_json::{Value, json};

/// Clave de localStorage de la sesion.
pub const CLAVE_SESION: &str = "ilico.sesion.v1";
/// Version del formato guardado. Si cambia, lo guardado con otra version se ignora.
const VERSION_SESION: u64 = 1;
/// Lo que tarda el "si" simulado del dueno de un dato (la Bandeja de Martin). Lo usan /descuento y /permisos.
pub const ESPERA_BANDEJA_MS: u64 = 1400;
/// Las preguntas de la entrevista van de 1 a 5.
const PREGUNTAS: std::ops::RangeInclusive<u8> = 1..=5;

/// Una respuesta de Sofia en la entrevista: numero de pregunta (1 a 5) y su texto.
#[derive(Clone, Debug, PartialEq)]
pub struct RespuestaEntrevista {
    pub pregunta: u8,
    pub texto: String,
}

/// Lo que se guarda entre visitas: respuestas, fuentes, reglas de permisos y las acciones que
/// Sofia aprobo o descarto.
#[derive(Clone, Debug, PartialEq)]
pub struct Sesion {
    pub respuestas: Vec<RespuestaEntrevista>,
    pub fuentes: Vec<Fuente>,
    pub reglas: Vec<ReglaCompartir>,
    /// Ids de acciones aprobadas (`Accion.id`).
    pub acciones_aprobadas: Vec<String>,
    /// Ids de acciones descartadas.
    pub acciones_descartadas: Vec<String>,
}

impl Sesion {
    /// La sesion de quien llega por primera vez: sin respuestas ni fuentes, con las reglas propuestas.
    pub fn inicial() -> Self {
        Self {
            respuestas: Vec::new(),
            fuentes: Vec::new(),
            reglas: reglas_propuestas(),
            acciones_aprobadas: Vec::new(),
            acciones_descartadas: Vec::new(),
        }
    }

    /// La misma sesion con las reglas en su propuesta y sin acciones aprobadas ni descartadas.
    /// Conserva respuestas y fuentes. No toca la entrada.
    pub fn con_permisos_reiniciados(&self) -> Self {
        let inicial = Self::inicial();
        Self {
            reglas: inicial.reglas,
            acciones_aprobadas: inicial.acciones_aprobadas,
            acciones_descartadas: inicial.acciones_descartadas,
            ..self.clone()
        }
    }

    /// True si la sesion es distinta de la de quien llega por primera vez: hay algo que seguir.
    pub fn tiene_avance(&self) -> bool {
        *self != Self::inicial()
    }

    /// True si ya hay una respuesta (aunque sea saltada) para cada una de las cinco preguntas.
    pub fn entrevista_completa(&self) -> bool {
        PREGUNTAS
            .clone()
            .all(|p| self.respuestas.iter().any(|r| r.pregunta == p))
    }
}

// ---------------------------------------------------------------------------
// Serializacion pura (con pruebas nativas)
// ---------------------------------------------------------------------------

const TODAS_LAS_FUENTES: [Fuente; 7] = [
    Fuente::Gmail,
    Fuente::WhatsApp,
    Fuente::Drive,
    Fuente::Calendar,
    Fuente::Slack,
    Fuente::Reunion,
    Fuente::Zoom,
];

fn fuente_a_texto(f: Fuente) -> &'static str {
    match f {
        Fuente::Gmail => "Gmail",
        Fuente::WhatsApp => "WhatsApp",
        Fuente::Drive => "Drive",
        Fuente::Calendar => "Calendar",
        Fuente::Slack => "Slack",
        Fuente::Reunion => "Reunion",
        Fuente::Zoom => "Zoom",
    }
}

fn texto_a_fuente(t: &str) -> Option<Fuente> {
    TODAS_LAS_FUENTES
        .iter()
        .copied()
        .find(|f| fuente_a_texto(*f) == t)
}

fn nivel_a_texto(n: Nivel) -> &'static str {
    match n {
        Nivel::Completo => "Completo",
        Nivel::SoloResumen => "SoloResumen",
        Nivel::Nunca => "Nunca",
    }
}

fn texto_a_nivel(t: &str) -> Option<Nivel> {
    [Nivel::Completo, Nivel::SoloResumen, Nivel::Nunca]
        .into_iter()
        .find(|n| nivel_a_texto(*n) == t)
}

fn estado_a_texto(e: EstadoRegla) -> &'static str {
    match e {
        EstadoRegla::Propuesta => "Propuesta",
        EstadoRegla::Aprobada => "Aprobada",
        EstadoRegla::Rechazada => "Rechazada",
    }
}

fn texto_a_estado(t: &str) -> Option<EstadoRegla> {
    [
        EstadoRegla::Propuesta,
        EstadoRegla::Aprobada,
        EstadoRegla::Rechazada,
    ]
    .into_iter()
    .find(|e| estado_a_texto(*e) == t)
}

/// La sesion como texto JSON.
pub fn serializar(sesion: &Sesion) -> String {
    let respuestas: Vec<Value> = sesion
        .respuestas
        .iter()
        .map(|r| json!({ "pregunta": r.pregunta, "texto": r.texto }))
        .collect();
    let fuentes: Vec<&str> = sesion.fuentes.iter().map(|f| fuente_a_texto(*f)).collect();
    let reglas: Vec<Value> = sesion
        .reglas
        .iter()
        .map(|r| {
            json!({
                "id": r.id,
                "nivel": nivel_a_texto(r.nivel),
                "estado": estado_a_texto(r.estado),
            })
        })
        .collect();
    json!({
        "v": VERSION_SESION,
        "respuestas": respuestas,
        "fuentes": fuentes,
        "reglas": reglas,
        "acciones_aprobadas": sesion.acciones_aprobadas,
        "acciones_descartadas": sesion.acciones_descartadas,
    })
    .to_string()
}

/// Una respuesta guardada. Estructura mala da error; una pregunta fuera de 1 a 5 se descarta.
fn leer_respuesta(v: &Value) -> Option<Option<RespuestaEntrevista>> {
    let pregunta = u8::try_from(v.get("pregunta")?.as_u64()?).ok();
    let texto = v.get("texto")?.as_str()?;
    Some(
        pregunta
            .filter(|p| PREGUNTAS.contains(p))
            .map(|pregunta| RespuestaEntrevista {
                pregunta,
                texto: texto.to_string(),
            }),
    )
}

/// Respuestas en orden de pregunta; si una pregunta viene repetida gana la ultima.
fn respuestas_unicas(leidas: Vec<RespuestaEntrevista>) -> Vec<RespuestaEntrevista> {
    let mut vistas: HashSet<u8> = HashSet::new();
    let mut unicas: Vec<RespuestaEntrevista> = leidas
        .into_iter()
        .rev()
        .filter(|r| vistas.insert(r.pregunta))
        .collect();
    unicas.sort_by_key(|r| r.pregunta);
    unicas
}

/// Lista de ids guardada bajo `clave`. Si la clave no esta (sesion guardada antes de que existiera)
/// da la lista vacia; si no es una lista, `None`. Los ids que no son texto se descartan sin tirar
/// la sesion. Los repetidos se unen en el primero.
fn leer_ids(v: &Value, clave: &str) -> Option<Vec<String>> {
    let Some(valor) = v.get(clave) else {
        return Some(Vec::new());
    };
    let mut ids: Vec<String> = Vec::new();
    for id in valor.as_array()? {
        let Some(id) = id.as_str() else {
            continue;
        };
        if !ids.iter().any(|i| i == id) {
            ids.push(id.to_string());
        }
    }
    Some(ids)
}

/// Reglas base con el nivel y el estado guardados encima. Ids desconocidos y valores
/// desconocidos se ignoran: esa regla queda como la propone memoria.
fn reglas_con_guardado(
    base: &[ReglaCompartir],
    guardadas: &[Value],
) -> Option<Vec<ReglaCompartir>> {
    let mut reglas = base.to_vec();
    for g in guardadas {
        let id = g.get("id")?.as_str()?;
        let nivel = g.get("nivel")?.as_str().and_then(texto_a_nivel);
        let estado = g.get("estado")?.as_str().and_then(texto_a_estado);
        let (Some(nivel), Some(estado)) = (nivel, estado) else {
            continue;
        };
        reglas = reglas
            .iter()
            .map(|r| {
                if r.id == id {
                    ReglaCompartir {
                        nivel,
                        estado,
                        ..r.clone()
                    }
                } else {
                    r.clone()
                }
            })
            .collect();
    }
    Some(reglas)
}

/// Lee una sesion guardada. `None` si el texto no es JSON, no tiene la forma esperada o es de
/// otra version: quien llama arranca limpio. `base` son las reglas que propone memoria hoy.
pub fn deserializar(texto: &str, base: &[ReglaCompartir]) -> Option<Sesion> {
    let v: Value = serde_json::from_str(texto).ok()?;
    if v.get("v")?.as_u64()? != VERSION_SESION {
        return None;
    }
    let leidas = v
        .get("respuestas")?
        .as_array()?
        .iter()
        .map(leer_respuesta)
        .collect::<Option<Vec<_>>>()?
        .into_iter()
        .flatten()
        .collect();
    let mut fuentes: Vec<Fuente> = Vec::new();
    for f in v.get("fuentes")?.as_array()? {
        let Some(fuente) = texto_a_fuente(f.as_str()?) else {
            continue;
        };
        if !fuentes.contains(&fuente) {
            fuentes.push(fuente);
        }
    }
    let reglas = reglas_con_guardado(base, v.get("reglas")?.as_array()?)?;
    Some(Sesion {
        respuestas: respuestas_unicas(leidas),
        fuentes,
        reglas,
        acciones_aprobadas: leer_ids(&v, "acciones_aprobadas")?,
        acciones_descartadas: leer_ids(&v, "acciones_descartadas")?,
    })
}

/// Lo que hay que escribir en localStorage. `None` cuando la sesion es la inicial: en ese caso
/// no se guarda nada y se borra lo que hubiera.
pub fn texto_a_guardar(sesion: &Sesion) -> Option<String> {
    sesion.tiene_avance().then(|| serializar(sesion))
}

// ---------------------------------------------------------------------------
// localStorage (solo en el navegador; en pruebas nativas no hace nada)
// ---------------------------------------------------------------------------

fn almacen() -> Option<web_sys::Storage> {
    #[cfg(target_arch = "wasm32")]
    {
        web_sys::window()?.local_storage().ok()?
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        None
    }
}

fn leer_guardado() -> Option<String> {
    almacen()?.get_item(CLAVE_SESION).ok()?
}

fn escribir_guardado(texto: &str) {
    let Some(a) = almacen() else {
        return;
    };
    if let Err(error) = a.set_item(CLAVE_SESION, texto) {
        // Cuota llena o almacenamiento bloqueado: la app sigue, pero esta visita no se recordara.
        web_sys::console::warn_1(
            &format!(
                "Ilico: no se pudo guardar la sesion en localStorage ({CLAVE_SESION}); \
                 tu avance no se recordara en la proxima visita: {error:?}"
            )
            .into(),
        );
    }
}

fn borrar_guardado() {
    if let Some(a) = almacen() {
        let _ = a.remove_item(CLAVE_SESION);
    }
}

// ---------------------------------------------------------------------------
// Estado
// ---------------------------------------------------------------------------

#[derive(Clone, Copy)]
pub struct EstadoApp {
    /// Datos ficticios de Andina (solo lectura).
    pub corpus: StoredValue<Corpus>,
    /// Reglas de permisos entre areas; /permisos las aprueba o rechaza, /descuento las lee.
    pub reglas: RwSignal<Vec<ReglaCompartir>>,
    /// Respuestas dadas en /entrevista, en orden.
    pub respuestas: RwSignal<Vec<RespuestaEntrevista>>,
    /// Fuentes conectadas en la entrevista; alimentan `mapa_parcial`.
    pub fuentes_conectadas: RwSignal<Vec<Fuente>>,
    /// Ids de acciones que Sofia aprobo (`Accion.id`).
    pub acciones_aprobadas: RwSignal<Vec<String>>,
    /// Ids de acciones descartadas.
    pub acciones_descartadas: RwSignal<Vec<String>>,
    /// Ids de pedidos que esperan el "si" simulado de su dueno. No se guarda: al recargar, el
    /// pedido vuelve a su estado anterior.
    pub esperando_si: RwSignal<Vec<String>>,
}

impl EstadoApp {
    /// Estado de una sesion nueva, o el guardado en localStorage si hay uno valido.
    pub fn nuevo() -> Self {
        let guardada = leer_guardado().and_then(|t| deserializar(&t, &reglas_propuestas()));
        Self::desde_sesion(guardada.unwrap_or_else(Sesion::inicial))
    }

    fn desde_sesion(sesion: Sesion) -> Self {
        Self {
            corpus: StoredValue::new(andina()),
            reglas: RwSignal::new(sesion.reglas),
            respuestas: RwSignal::new(sesion.respuestas),
            fuentes_conectadas: RwSignal::new(sesion.fuentes),
            acciones_aprobadas: RwSignal::new(sesion.acciones_aprobadas),
            acciones_descartadas: RwSignal::new(sesion.acciones_descartadas),
            esperando_si: RwSignal::new(Vec::new()),
        }
    }

    /// Lee el estado desde el contexto. Panica si `main.rs` no lo entrego.
    pub fn usar() -> Self {
        expect_context::<Self>()
    }

    /// Lo que se guarda de la sesion ahora mismo (lee los signals, asi que un `Effect` la sigue).
    pub fn sesion(&self) -> Sesion {
        Sesion {
            respuestas: self.respuestas.get(),
            fuentes: self.fuentes_conectadas.get(),
            reglas: self.reglas.get(),
            acciones_aprobadas: self.acciones_aprobadas.get(),
            acciones_descartadas: self.acciones_descartadas.get(),
        }
    }

    /// Lo mismo que `sesion` pero sin suscribirse: para leerla una vez al montar una pagina.
    pub fn sesion_sin_seguir(&self) -> Sesion {
        Sesion {
            respuestas: self.respuestas.get_untracked(),
            fuentes: self.fuentes_conectadas.get_untracked(),
            reglas: self.reglas.get_untracked(),
            acciones_aprobadas: self.acciones_aprobadas.get_untracked(),
            acciones_descartadas: self.acciones_descartadas.get_untracked(),
        }
    }

    /// Guarda la sesion en localStorage cada vez que cambia. Se llama una vez, desde `App`.
    pub fn activar_persistencia(self) {
        Effect::new(move |_| match texto_a_guardar(&self.sesion()) {
            Some(texto) => escribir_guardado(&texto),
            None => borrar_guardado(),
        });
    }

    /// Reinicio de /permisos: las seis reglas vuelven a propuestas y se borran las acciones
    /// aprobadas o descartadas (se tomaron con un permiso que ya no existe). No toca la
    /// entrevista ni las fuentes. Ese cambio se guarda solo, porque `activar_persistencia`
    /// sigue la sesion completa.
    pub fn reiniciar_permisos(&self) {
        let nueva = self.sesion_sin_seguir().con_permisos_reiniciados();
        self.reglas.set(nueva.reglas);
        self.acciones_aprobadas.set(nueva.acciones_aprobadas);
        self.acciones_descartadas.set(nueva.acciones_descartadas);
        self.esperando_si.set(Vec::new());
    }

    /// Vuelve todo al principio y borra lo guardado: respuestas y fuentes de la entrevista,
    /// reglas de permisos (las seis quedan propuestas) y acciones aprobadas o descartadas.
    /// Es el reinicio TOTAL y lo llama la bienvenida ("Empezar de nuevo" y "Empezar"). El
    /// "Volver a empezar" de `/permisos` usa `reiniciar_permisos`, que conserva la entrevista.
    pub fn reiniciar_sesion(&self) {
        let inicial = Sesion::inicial();
        self.reglas.set(inicial.reglas);
        self.respuestas.set(inicial.respuestas);
        self.fuentes_conectadas.set(inicial.fuentes);
        self.acciones_aprobadas.set(inicial.acciones_aprobadas);
        self.acciones_descartadas.set(inicial.acciones_descartadas);
        self.esperando_si.set(Vec::new());
        borrar_guardado();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn con_cambios() -> Sesion {
        let mut reglas = reglas_propuestas();
        reglas[0] = ReglaCompartir {
            nivel: Nivel::SoloResumen,
            estado: EstadoRegla::Aprobada,
            ..reglas[0].clone()
        };
        reglas[1] = ReglaCompartir {
            estado: EstadoRegla::Rechazada,
            ..reglas[1].clone()
        };
        Sesion {
            respuestas: vec![
                RespuestaEntrevista {
                    pregunta: 1,
                    texto: "Precios y descuentos".to_string(),
                },
                RespuestaEntrevista {
                    pregunta: 4,
                    texto: "Perseguir respuestas, \"buscar\" precios\ny más".to_string(),
                },
            ],
            fuentes: vec![Fuente::Gmail, Fuente::Drive, Fuente::Zoom],
            reglas,
            acciones_aprobadas: vec!["acc-1".to_string(), "acc-3".to_string()],
            acciones_descartadas: vec!["acc-2".to_string()],
        }
    }

    #[test]
    fn lo_guardado_vuelve_igual() {
        let sesion = con_cambios();
        let texto = serializar(&sesion);
        assert_eq!(deserializar(&texto, &reglas_propuestas()), Some(sesion));
    }

    #[test]
    fn la_sesion_inicial_no_se_guarda() {
        assert_eq!(texto_a_guardar(&Sesion::inicial()), None);
        let texto = texto_a_guardar(&con_cambios()).expect("hay cambios");
        assert!(texto.contains("\"v\":1"));
    }

    #[test]
    fn la_sesion_inicial_vuelve_igual() {
        let texto = serializar(&Sesion::inicial());
        assert_eq!(
            deserializar(&texto, &reglas_propuestas()),
            Some(Sesion::inicial())
        );
    }

    #[test]
    fn un_json_roto_o_de_otra_forma_se_ignora() {
        let base = reglas_propuestas();
        let malos = [
            "",
            "{",
            "no es json",
            "null",
            "[]",
            "{}",
            r#"{"v":2,"respuestas":[],"fuentes":[],"reglas":[]}"#,
            r#"{"v":"1","respuestas":[],"fuentes":[],"reglas":[]}"#,
            r#"{"v":1,"fuentes":[],"reglas":[]}"#,
            r#"{"v":1,"respuestas":{},"fuentes":[],"reglas":[]}"#,
            r#"{"v":1,"respuestas":[{"pregunta":"1","texto":"x"}],"fuentes":[],"reglas":[]}"#,
            r#"{"v":1,"respuestas":[{"pregunta":1}],"fuentes":[],"reglas":[]}"#,
            r#"{"v":1,"respuestas":[],"fuentes":[3],"reglas":[]}"#,
            r#"{"v":1,"respuestas":[],"fuentes":[],"reglas":[{"id":"x"}]}"#,
            r#"{"v":1,"respuestas":[],"fuentes":[],"reglas":"todas"}"#,
            r#"{"v":1,"respuestas":[],"fuentes":[],"reglas":[],"acciones_aprobadas":7}"#,
        ];
        for malo in malos {
            assert_eq!(deserializar(malo, &base), None, "debia ignorar: {malo}");
        }
    }

    #[test]
    fn valores_desconocidos_se_descartan_sin_tumbar_el_resto() {
        let base = reglas_propuestas();
        let id = base[2].id.clone();
        let texto = format!(
            r#"{{"v":1,
              "respuestas":[{{"pregunta":9,"texto":"fuera"}},{{"pregunta":0,"texto":"fuera"}},{{"pregunta":300,"texto":"fuera"}},{{"pregunta":2,"texto":"Ana"}}],
              "fuentes":["Gmail","Telegram","Gmail","Slack"],
              "reglas":[{{"id":"no-existe","nivel":"Nunca","estado":"Aprobada"}},
                        {{"id":"{id}","nivel":"Casi","estado":"Aprobada"}},
                        {{"id":"{}","nivel":"Nunca","estado":"Aprobada"}}]}}"#,
            base[3].id
        );
        let s = deserializar(&texto, &base).expect("la forma es valida");
        assert_eq!(
            s.respuestas,
            vec![RespuestaEntrevista {
                pregunta: 2,
                texto: "Ana".to_string()
            }]
        );
        assert_eq!(s.fuentes, vec![Fuente::Gmail, Fuente::Slack]);
        assert_eq!(s.reglas.len(), base.len());
        assert_eq!(
            s.reglas[2], base[2],
            "nivel desconocido: queda como propone memoria"
        );
        assert_eq!(s.reglas[3].nivel, Nivel::Nunca);
        assert_eq!(s.reglas[3].estado, EstadoRegla::Aprobada);
    }

    #[test]
    fn el_texto_de_las_reglas_lo_pone_memoria_no_lo_guardado() {
        let base = reglas_propuestas();
        let texto = format!(
            r#"{{"v":1,"respuestas":[],"fuentes":[],
              "reglas":[{{"id":"{}","nivel":"Completo","estado":"Propuesta","por_que":"texto viejo","dato":"viejo"}}]}}"#,
            base[0].id
        );
        let s = deserializar(&texto, &base).expect("valido");
        assert_eq!(s.reglas[0].por_que, base[0].por_que);
        assert_eq!(s.reglas[0].dato, base[0].dato);
    }

    #[test]
    fn las_respuestas_salen_en_orden_y_la_ultima_repetida_gana() {
        let texto = r#"{"v":1,"fuentes":[],"reglas":[],"respuestas":[
            {"pregunta":3,"texto":"c"},{"pregunta":1,"texto":"a"},{"pregunta":3,"texto":"c2"}]}"#;
        let s = deserializar(texto, &reglas_propuestas()).expect("valido");
        let pares: Vec<(u8, &str)> = s
            .respuestas
            .iter()
            .map(|r| (r.pregunta, r.texto.as_str()))
            .collect();
        assert_eq!(pares, vec![(1, "a"), (3, "c2")]);
    }

    #[test]
    fn cada_fuente_nivel_y_estado_va_y_vuelve() {
        for f in TODAS_LAS_FUENTES {
            assert_eq!(texto_a_fuente(fuente_a_texto(f)), Some(f));
        }
        for n in [Nivel::Completo, Nivel::SoloResumen, Nivel::Nunca] {
            assert_eq!(texto_a_nivel(nivel_a_texto(n)), Some(n));
        }
        for e in [
            EstadoRegla::Propuesta,
            EstadoRegla::Aprobada,
            EstadoRegla::Rechazada,
        ] {
            assert_eq!(texto_a_estado(estado_a_texto(e)), Some(e));
        }
        assert_eq!(texto_a_fuente("gmail"), None);
    }

    #[test]
    fn las_acciones_aprobadas_y_descartadas_van_y_vuelven() {
        let sesion = Sesion {
            acciones_aprobadas: vec!["a".to_string(), "b \"x\"".to_string()],
            acciones_descartadas: vec!["c".to_string()],
            ..Sesion::inicial()
        };
        let texto = texto_a_guardar(&sesion).expect("hay acciones: se guarda");
        let leida = deserializar(&texto, &reglas_propuestas()).expect("valido");
        assert_eq!(leida, sesion);
    }

    #[test]
    fn un_json_viejo_sin_acciones_se_lee_con_listas_vacias() {
        let base = reglas_propuestas();
        let viejo = format!(
            r#"{{"v":1,"respuestas":[{{"pregunta":1,"texto":"Ana"}}],"fuentes":["Gmail"],
              "reglas":[{{"id":"{}","nivel":"Nunca","estado":"Aprobada"}}]}}"#,
            base[0].id
        );
        let s = deserializar(&viejo, &base).expect("el formato viejo sigue valido");
        assert!(s.acciones_aprobadas.is_empty());
        assert!(s.acciones_descartadas.is_empty());
        assert_eq!(s.respuestas.len(), 1);
        assert_eq!(s.fuentes, vec![Fuente::Gmail]);
        assert_eq!(s.reglas[0].nivel, Nivel::Nunca);
    }

    #[test]
    fn acciones_mal_formadas_se_ignoran_y_las_repetidas_se_unen() {
        let base = reglas_propuestas();
        for malo in [
            r#""acciones_aprobadas":"a""#,
            r#""acciones_descartadas":{}"#,
        ] {
            let texto = format!(r#"{{"v":1,"respuestas":[],"fuentes":[],"reglas":[],{malo}}}"#);
            assert_eq!(deserializar(&texto, &base), None, "debia ignorar: {malo}");
        }
        let repetidas = r#"{"v":1,"respuestas":[],"fuentes":[],"reglas":[],
            "acciones_aprobadas":["a","b","a"],"acciones_descartadas":["c","c"]}"#;
        let s = deserializar(repetidas, &base).expect("valido");
        assert_eq!(s.acciones_aprobadas, vec!["a".to_string(), "b".to_string()]);
        assert_eq!(s.acciones_descartadas, vec!["c".to_string()]);
    }

    #[test]
    fn un_id_invalido_no_tira_la_sesion_y_se_conservan_los_validos() {
        let base = reglas_propuestas();
        let mezclada = format!(
            r#"{{"v":1,"respuestas":[{{"pregunta":1,"texto":"Ana"}}],"fuentes":["Gmail"],
              "reglas":[{{"id":"{}","nivel":"Nunca","estado":"Aprobada"}}],
              "acciones_aprobadas":["a",1,"b",null,"a",{{"x":2}}],
              "acciones_descartadas":[7,"c",true,"d"]}}"#,
            base[0].id
        );
        let s = deserializar(&mezclada, &base).expect("la sesion sigue valida");
        assert_eq!(s.acciones_aprobadas, vec!["a".to_string(), "b".to_string()]);
        assert_eq!(
            s.acciones_descartadas,
            vec!["c".to_string(), "d".to_string()]
        );
        assert_eq!(s.respuestas.len(), 1, "las respuestas se conservan");
        assert_eq!(s.fuentes, vec![Fuente::Gmail]);
        assert_eq!(s.reglas[0].nivel, Nivel::Nunca, "las reglas se conservan");

        let solo_invalidos = r#"{"v":1,"respuestas":[],"fuentes":[],"reglas":[],
            "acciones_aprobadas":[1],"acciones_descartadas":[null]}"#;
        let s = deserializar(solo_invalidos, &base).expect("valida");
        assert!(s.acciones_aprobadas.is_empty());
        assert!(s.acciones_descartadas.is_empty());
    }

    #[test]
    fn tiene_avance_solo_si_algo_cambio() {
        assert!(!Sesion::inicial().tiene_avance());
        assert!(con_cambios().tiene_avance());
        let solo_accion = Sesion {
            acciones_descartadas: vec!["x".to_string()],
            ..Sesion::inicial()
        };
        assert!(solo_accion.tiene_avance());
        let solo_regla = Sesion {
            reglas: con_cambios().reglas,
            ..Sesion::inicial()
        };
        assert!(solo_regla.tiene_avance());
    }

    #[test]
    fn la_entrevista_esta_completa_con_las_cinco_preguntas() {
        let respuesta = |n: u8| RespuestaEntrevista {
            pregunta: n,
            texto: String::new(),
        };
        let cinco = Sesion {
            respuestas: (1..=5).map(respuesta).collect(),
            ..Sesion::inicial()
        };
        assert!(cinco.entrevista_completa());
        let tres = Sesion {
            respuestas: (1..=3).map(respuesta).collect(),
            ..Sesion::inicial()
        };
        assert!(!tres.entrevista_completa());
        assert!(!Sesion::inicial().entrevista_completa());
    }

    #[test]
    fn serializar_no_cambia_la_entrada() {
        let sesion = con_cambios();
        let copia = sesion.clone();
        let _ = serializar(&sesion);
        assert_eq!(sesion, copia);
    }

    #[test]
    fn reiniciar_sesion_deja_todo_como_al_llegar() {
        let dueno = Owner::new();
        dueno.with(|| {
            let estado = EstadoApp::desde_sesion(con_cambios());
            estado.acciones_aprobadas.set(vec!["a".to_string()]);
            estado.acciones_descartadas.set(vec!["b".to_string()]);
            assert_ne!(estado.sesion(), Sesion::inicial());
            estado.reiniciar_sesion();
            assert_eq!(estado.sesion(), Sesion::inicial());
            assert!(estado.acciones_aprobadas.get().is_empty());
            assert!(estado.acciones_descartadas.get().is_empty());
        });
    }

    #[test]
    fn reiniciar_permisos_limpia_reglas_y_acciones_pero_no_la_entrevista() {
        let sesion = Sesion {
            acciones_aprobadas: vec!["a".to_string()],
            acciones_descartadas: vec!["b".to_string()],
            ..con_cambios()
        };
        let copia = sesion.clone();
        let nueva = sesion.con_permisos_reiniciados();
        assert_eq!(sesion, copia, "no muta la entrada");
        assert_eq!(nueva.reglas, reglas_propuestas());
        assert!(nueva.acciones_aprobadas.is_empty());
        assert!(nueva.acciones_descartadas.is_empty());
        assert_eq!(
            nueva.respuestas, sesion.respuestas,
            "la entrevista se queda"
        );
        assert_eq!(nueva.fuentes, sesion.fuentes, "las fuentes se quedan");
        assert_eq!(
            Sesion::inicial().con_permisos_reiniciados(),
            Sesion::inicial()
        );
    }

    #[test]
    fn los_reinicios_cortan_las_esperas_de_si_pendientes() {
        let dueno = Owner::new();
        dueno.with(|| {
            let estado = EstadoApp::desde_sesion(con_cambios());
            estado.esperando_si.set(vec!["a".to_string()]);
            estado.reiniciar_permisos();
            assert!(estado.esperando_si.get().is_empty(), "reinicio de permisos");
            estado.esperando_si.set(vec!["a".to_string()]);
            estado.reiniciar_sesion();
            assert!(estado.esperando_si.get().is_empty(), "reinicio total");
            assert!(!texto_a_guardar(&estado.sesion()).is_some_and(|t| t.contains("esperando")));
        });
    }

    #[test]
    fn reiniciar_permisos_en_el_estado_borra_acciones_de_un_permiso_que_ya_no_existe() {
        let dueno = Owner::new();
        dueno.with(|| {
            let estado = EstadoApp::desde_sesion(con_cambios());
            estado.acciones_aprobadas.set(vec!["a".to_string()]);
            estado.acciones_descartadas.set(vec!["b".to_string()]);
            let respuestas = estado.respuestas.get();
            estado.reiniciar_permisos();
            assert_eq!(estado.reglas.get(), reglas_propuestas());
            assert!(estado.acciones_aprobadas.get().is_empty());
            assert!(estado.acciones_descartadas.get().is_empty());
            assert_eq!(estado.respuestas.get(), respuestas);
        });
    }
}
