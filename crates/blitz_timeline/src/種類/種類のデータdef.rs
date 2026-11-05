//! クリップとシグナルが種類のために持つデータ。中身はこのクレートが読まず、同じ種類の名前を持つクリップの種類かシグナルの種類だけが読む。

use blitz_design::{MValueObject, M不変Data};

/// 種類のデータとは、クリップまたはシグナルが持つ、中身をこのクレートが解釈しないバイト列のことである。クリップの種類かシグナルの種類だけが読む。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct 種類のデータ(Vec<u8>);

impl M不変Data for 種類のデータ {}
impl MValueObject for 種類のデータ {}

impl 種類のデータ {
    /// バイト列を種類のデータとして包む。
    pub fn fromバイト列(バイト列: Vec<u8>) -> Self {
        Self(バイト列)
    }

    /// 種類のデータをバイト列で読む。
    pub fn バイト列(&self) -> &[u8] {
        &self.0
    }
}
