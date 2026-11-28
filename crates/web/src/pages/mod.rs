//! Una pagina por archivo.

mod bienvenida;
mod descuento;
mod enfriandose;
mod entrevista;
mod inicio;
mod mapa;
mod permisos;
mod preguntale;
mod primer_dia;
mod visita;

pub use bienvenida::Bienvenida;
pub use descuento::Descuento;
pub use enfriandose::Enfriandose;
pub use entrevista::Entrevista;
pub use inicio::Inicio;
pub use mapa::{Mapa, MapaVivo};
pub use permisos::Permisos;
pub use preguntale::Preguntale;
pub use primer_dia::PrimerDia;
pub use visita::Visita;
