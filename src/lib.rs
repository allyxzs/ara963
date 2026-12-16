//! ARA 963 · Neurociência Computacional — cérebro modelado, simulado
//! e compreendido, 100% local em português.
//!
//! Rede neural de BRINQUEDO (6 neurônios, sinapses com peso, ativação
//! tanh e plasticidade de Hebb simulada e rotulada: "neurônios que
//! disparam juntos, ligam-se juntos"). Não é um cérebro, não usa dados
//! reais de ninguém e não diagnostica nada — é um modelo didático
//! determinístico para ver atividade e aprendizagem acontecerem.
//! Só stdlib do Rust: nenhuma crate externa, nenhuma rede (o servidor
//! escuta apenas em 127.0.0.1:9630).

pub mod grafico;
pub mod rede;
pub mod web;
