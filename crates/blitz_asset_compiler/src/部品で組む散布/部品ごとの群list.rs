//! @explain 部品の種類ごとの群を、描画対象・置いた個体の数・参照ファイルと一緒にシーンへ渡す値。

use crate::置いた個体の数def::置いた個体の数;
use blitz_engine::描画対象データ;
use std::path::PathBuf;

/// @explain @contract 部品の種類ごとの群の一覧。描画対象の数は部品の種類数であり、散らした本数ではない。
pub(crate) struct 部品ごとの群List {
    描画対象一覧: Vec<描画対象データ>,
    置いた個体の数: 置いた個体の数,
    参照ファイル一覧: Vec<PathBuf>,
}

impl 部品ごとの群List {
    pub(crate) fn from描画対象と置いた個体の数と参照ファイル(描画対象一覧: Vec<描画対象データ>, 置いた個体の数: 置いた個体の数, 参照ファイル一覧: Vec<PathBuf>) -> Self {
        Self {
            描画対象一覧,
            置いた個体の数,
            参照ファイル一覧,
        }
    }
}

impl crate::組み立て中のシーンdef::シーンへ積む群 for 部品ごとの群List {
    type 描画対象List = Vec<描画対象データ>;
    fn into描画対象と置いた個体の数と参照ファイル(self) -> (Self::描画対象List, 置いた個体の数, Vec<PathBuf>) {
        (self.描画対象一覧, self.置いた個体の数, self.参照ファイル一覧)
    }
}
