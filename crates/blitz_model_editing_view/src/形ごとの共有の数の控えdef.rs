//! @explain ファイルの識別子と更新番号を鍵にした、形ごとの共有の数の控え。

use std::sync::Arc;

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::開いている編集ファイルの識別子と更新番号;
use blitz_prefab_editing_core::形ごとの共有の数Map;

use crate::映しているプレハブdef::映しているプレハブ;

/// @explain 形ごとの共有の数の控えとは、1つのプレハブの共有の数の表を、計算した時点の鍵と一緒に持つ値のことである。
#[derive(Debug, Clone, Default)]
pub(crate) struct 形ごとの共有の数の控え(Option<(開いている編集ファイルの識別子と更新番号, Arc<形ごとの共有の数Map>)>);

impl PartialEq for 形ごとの共有の数の控え {
    fn eq(&self, 相手: &Self) -> bool {
        self.0.as_ref().map(|(鍵, _)| 鍵) == 相手.0.as_ref().map(|(鍵, _)| 鍵)
    }
}

impl M不変Data for 形ごとの共有の数の控え {}
impl MValueObject for 形ごとの共有の数の控え {}

impl 形ごとの共有の数の控え {
    /// @explain ファイルの鍵が同じときは表を共有し、鍵が替わったときは現在の木から表を作る。
    #[must_use]
    pub(crate) fn withファイルに揃えた値(&self, ファイル: &映しているプレハブ<'_>) -> Self {
        Self(Some((ファイル.識別子と更新番号(), self.calc共有の数map(ファイル))))
    }

    /// @explain 控えの鍵が合うときは既存の表を返し、合わなければ現在の木から表を作る。
    pub(crate) fn calc共有の数map(&self, ファイル: &映しているプレハブ<'_>) -> Arc<形ごとの共有の数Map> {
        match &self.0 {
            Some((鍵, 表)) if *鍵 == ファイル.識別子と更新番号() => Arc::clone(表),
            Some(_) | None => Arc::new(ファイル.プレハブ().木().calc形ごとの共有の数map()),
        }
    }
}
