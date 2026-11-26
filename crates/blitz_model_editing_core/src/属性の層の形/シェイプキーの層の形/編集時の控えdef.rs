//! シェイプキーが編集時に控えた形と、その頂点順の変位。
use super::super::控えた形;
use super::シェイプキーの変位listdef::シェイプキーの変位List;
use blitz_design::{MValueObject, M不変Data};
use blitz_math::{ローカル, 変位};
use std::sync::Arc;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct 編集時の控え {
    形: Arc<控えた形>,
    変位list: Arc<シェイプキーの変位List>,
}
impl M不変Data for 編集時の控え {}
impl MValueObject for 編集時の控え {}

impl 編集時の控え {
    pub(crate) fn try_from形と変位list(形: Arc<控えた形>, 変位list: Vec<変位<ローカル>>) -> Result<Self, 編集時の控えの生成Error> {
        if 形.頂点list().len() != 変位list.len() {
            return Err(編集時の控えの生成Error::変位数が頂点数と違う);
        }
        if !変位list.iter().all(|変位| 変位.有限か()) {
            return Err(編集時の控えの生成Error::変位が有限でない);
        }
        Ok(Self {
            形,
            変位list: Arc::new(シェイプキーの変位List::from変位list(変位list)),
        })
    }
    // 控えた形だけを差し替えた控え。変位の列は共有する。頂点の数が同じという前提を型が確かめないため、使い手は、識別子の実体だけを揃える計算(`シェイプキーの控えの識別子を揃える計算.rs`)に限る。
    #[must_use]
    pub(super) fn with形(&self, 形: Arc<控えた形>) -> Self {
        Self {
            形,
            変位list: Arc::clone(&self.変位list),
        }
    }
    pub(crate) fn 形(&self) -> &Arc<控えた形> {
        &self.形
    }
    pub(crate) fn 変位list(&self) -> &[変位<ローカル>] {
        self.変位list.変位list()
    }
}

/// 編集時の控えの生成Errorとは、編集時の控えを作れない理由のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum 編集時の控えの生成Error {
    /// 変位の数が控えた形の頂点数と一致しない。
    #[error("シェイプキーの変位数が頂点数と違う")]
    変位数が頂点数と違う,
    /// 有限でない成分がある。
    #[error("シェイプキーの変位が有限でない")]
    変位が有限でない,
}
impl M不変Data for 編集時の控えの生成Error {}
impl MValueObject for 編集時の控えの生成Error {}
