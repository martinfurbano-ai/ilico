//! Tipos compartidos (contrato). No se cambian sin pasar por el coordinador.

use crate::fecha::Fecha;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Area {
    Direccion,
    Ventas,
    Finanzas,
    Operaciones,
    Marketing,
    Legal,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Fuente {
    Gmail,
    WhatsApp,
    Drive,
    Calendar,
    Slack,
    HojaClientes,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Persona {
    pub id: String,
    pub nombre: String,
    pub rol: String,
    pub area: Area,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Cliente {
    pub id: String,
    pub nombre: String,
    pub segmento: String,
    pub contacto: String,
    pub contacto_rol: String,
    pub ciudad: String,
    pub canal_preferido: Fuente,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Registro {
    pub id: String,
    pub fuente: Fuente,
    pub area: Area,
    pub fecha: Fecha,
    pub autor_id: String,
    pub cliente_id: Option<String>,
    pub titulo: String,
    pub cuerpo: String,
    pub ubicacion: String,
    pub etiquetas: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Factura {
    pub id: String,
    pub cliente_id: String,
    pub monto: u64,
    pub emitida: Fecha,
    pub vence: Fecha,
    pub pagada: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Pedido {
    pub id: String,
    pub cliente_id: String,
    pub fecha: Fecha,
    pub producto: String,
    pub kilos: u32,
    pub precio_kilo: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Corpus {
    pub empresa: String,
    pub personas: Vec<Persona>,
    pub clientes: Vec<Cliente>,
    pub registros: Vec<Registro>,
    pub facturas: Vec<Factura>,
    pub pedidos: Vec<Pedido>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Cita {
    pub registro_id: String,
    pub fuente: Fuente,
    pub ubicacion: String,
    pub detalle: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TipoAccion {
    BorradorCorreo,
    BorradorWhatsApp,
    PedirAprobacion,
    AgendarLlamada,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Accion {
    pub id: String,
    pub tipo: TipoAccion,
    pub agente: String,
    pub para: String,
    pub asunto: String,
    pub cuerpo: String,
    pub fuentes: Vec<Cita>,
    pub requiere_si_de: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tono {
    Bien,
    Atencion,
    Riesgo,
    Neutro,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Hallazgo {
    pub id: String,
    pub titulo: String,
    pub detalle: String,
    pub tono: Tono,
    pub cliente_id: Option<String>,
    pub fuentes: Vec<Cita>,
    pub accion: Option<Accion>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ClienteFrio {
    pub cliente: Cliente,
    pub dias_silencio: i64,
    pub ultima_senal: String,
    pub por_que_importa: String,
    pub siguiente_paso: String,
    pub borrador: Accion,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Brief {
    pub cliente: Cliente,
    pub quien_decide: String,
    pub que_compran: Vec<String>,
    pub ultimo_pedido: Option<Pedido>,
    pub promesas: Vec<String>,
    pub problemas_abiertos: Vec<String>,
    pub que_proponer: Vec<String>,
    pub fuentes: Vec<Cita>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DecisionDescuento {
    pub cliente: Cliente,
    pub pedido_pct: u8,
    pub recomendado_pct: u8,
    pub veredicto: String,
    pub razones: Vec<String>,
    pub condicion: Option<String>,
    pub borrador: Option<Accion>,
    pub fuentes: Vec<Cita>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Respuesta {
    pub pregunta: String,
    pub titulo: String,
    pub cuerpo: String,
    pub items: Vec<String>,
    pub fuentes: Vec<Cita>,
    pub acciones: Vec<Accion>,
    pub sabe: bool,
    pub derivar_a: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Nodo {
    Fuente(Fuente),
    Persona(String),
    Cliente(String),
    Tema(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct NodoMapa {
    pub id: String,
    pub etiqueta: String,
    pub nodo: Nodo,
    pub peso: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Hilo {
    pub de: String,
    pub a: String,
    pub peso: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Mapa {
    pub nodos: Vec<NodoMapa>,
    pub hilos: Vec<Hilo>,
    pub conteos: Vec<(Fuente, u32)>,
    pub donde_vive: Vec<(String, String)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Nivel {
    Completo,
    SoloResumen,
    Nunca,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EstadoRegla {
    Propuesta,
    Aprobada,
    Rechazada,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReglaCompartir {
    pub id: String,
    pub de: Area,
    pub a: Area,
    pub dato: String,
    pub nivel: Nivel,
    pub dueno_id: String,
    pub estado: EstadoRegla,
    pub por_que: String,
}
