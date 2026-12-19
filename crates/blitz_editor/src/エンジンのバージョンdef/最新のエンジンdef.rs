//! @explain 最新のエンジンの型。最新とは、エンジンのリポジトリの `origin/main` の先端のことである。

use super::エンジンのバージョン;
use blitz_design::{MValueObject, M不変Data};

/// @explain 最新の確かめ方Kindとは、比べた最新を、今 `git fetch` で取ったか、取れずに手元の `origin/main` のまま使ったかの区別のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum 最新の確かめ方Kind {
    今取った,
    前に取ったまま,
}
impl M不変Data for 最新の確かめ方Kind {}
impl MValueObject for 最新の確かめ方Kind {}

/// @explain 最新のエンジンとは、`origin/main` の先端のバージョンと、その確かめ方の組のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct 最新のエンジン {
    バージョン: エンジンのバージョン,
    確かめ方: 最新の確かめ方Kind,
}
impl M不変Data for 最新のエンジン {}
impl MValueObject for 最新のエンジン {}
impl 最新のエンジン {
    pub(crate) fn fromバージョンと確かめ方(バージョン: エンジンのバージョン, 確かめ方: 最新の確かめ方Kind) -> Self {
        Self { バージョン, 確かめ方 }
    }
    pub(crate) fn バージョン(&self) -> &エンジンのバージョン {
        &self.バージョン
    }
    pub(crate) fn 確かめ方(&self) -> 最新の確かめ方Kind {
        self.確かめ方
    }
}
