//! @explain 控えた形の頂点順に保持するシェイプキーのローカル変位。
use blitz_design::M共有される不変Data;
use blitz_math::{ローカル, 変位};

#[derive(Debug, PartialEq)]
pub(super) struct シェイプキーの変位List(Vec<変位<ローカル>>);

impl M共有される不変Data for シェイプキーの変位List {}

impl シェイプキーの変位List {
    pub(super) fn from変位list(変位list: Vec<変位<ローカル>>) -> Self {
        Self(変位list)
    }

    pub(super) fn 変位list(&self) -> &[変位<ローカル>] {
        &self.0
    }
}
