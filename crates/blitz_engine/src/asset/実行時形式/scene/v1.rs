//! 版1のシーンと、最新版への変換。版1は描画形状の判別を持たず、すべての描画対象がちょうど1つのメッシュで描かれる。
//! 版1専用の型を残して変換で最新版へ写すため、最新版の型に「版1にはこの欄が無い」という分岐が入り込まない。
//! 参照: `_doc/設計/地形とカメラ相対描画.md`「地形の表現」

#[path = "v1/read.rs"]
mod read;
#[cfg(test)]
#[path = "v1/write.rs"]
mod write;
#[cfg(test)]
#[path = "v1/変換tests.rs"]
mod 変換tests;

use blitz_math::{ローカル, ワールド, 変換};

use crate::asset::アニメーションクリップdef::アニメーションクリップ;
use crate::asset::シーンデータdef::シーンデータ;
use crate::asset::スキンデータdef::スキンデータ;
use crate::asset::マテリアルデータdef::マテリアルデータ;
use crate::asset::メッシュデータdef::メッシュデータ;
use crate::asset::描画対象の識別子::描画対象ID;
use crate::asset::描画対象データdef::描画対象データ;
use crate::asset::描画形状def::描画形状;
use crate::asset::材質集合def::材質集合;
use crate::チャンク座標;

pub(super) use read::try_シーン内容を読む;

pub(super) struct シーン版1 {
    先頭の描画対象: 描画対象版1,
    残りの描画対象一覧: Vec<描画対象版1>,
    スキン: Option<スキンデータ>,
    アニメーション一覧: Vec<アニメーションクリップ>,
}

pub(super) struct 描画対象版1 {
    識別子: 描画対象ID,
    所有チャンク: チャンク座標,
    ローカルからワールド: 変換<ローカル, ワールド>,
    メッシュ: メッシュデータ,
    マテリアル: マテリアルデータ,
}

impl シーン版1 {
    /// 版1の全描画対象は通常メッシュとして最新版へ移る。参照ファイル一覧は読込器がファイルパスを足すため空で作る。
    pub(super) fn into最新(self) -> シーンデータ {
        シーンデータ::new(
            self.先頭の描画対象.into最新(),
            self.残りの描画対象一覧.into_iter().map(描画対象版1::into最新).collect(),
            Vec::new(),
            self.スキン,
            self.アニメーション一覧,
        )
    }
}

impl 描画対象版1 {
    fn into最新(self) -> 描画対象データ {
        描画対象データ::new(self.識別子, self.所有チャンク, self.ローカルからワールド, 描画形状::通常メッシュ(self.メッシュ), 材質集合::from単一材質(self.マテリアル))
    }
}
