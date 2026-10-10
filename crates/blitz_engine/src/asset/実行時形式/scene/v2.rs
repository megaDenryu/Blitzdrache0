//! 版2のシーンと、最新版への変換。版2は描画形状として通常メッシュと地形LODメッシュ群の2つだけを判別し、インスタンス群を表せない。
//! 版2専用の型を残して変換で最新版へ写すため、最新版の型に「版2にはこの変種が無い」という分岐が入り込まない。
//! 参照: `_doc/設計/アセット実行時形式.md`「シーン内容の版2」

#[path = "v2/read.rs"]
mod read;
#[cfg(test)]
#[path = "v2/write.rs"]
mod write;
#[cfg(test)]
#[path = "v2/変換tests.rs"]
mod 変換tests;

use blitz_math::{ローカル, ワールド, 変換};

use crate::asset::アニメーションクリップdef::アニメーションクリップ;
use crate::asset::シーンデータdef::シーンデータ;
use crate::asset::スキンデータdef::スキンデータ;
use crate::asset::マテリアルデータdef::マテリアルデータ;
use crate::asset::メッシュデータdef::メッシュデータ;
use crate::asset::地形詳細段のメッシュ群::地形LODメッシュ群;
use crate::asset::描画対象の識別子::描画対象ID;
use crate::asset::描画対象データdef::描画対象データ;
use crate::asset::描画形状def::描画形状;
use crate::asset::材質集合def::材質集合;
use crate::チャンク座標;

pub(super) use read::try_シーン内容を読む;

pub(super) struct シーン版2 {
    先頭の描画対象: 描画対象版2,
    残りの描画対象一覧: Vec<描画対象版2>,
    スキン: Option<スキンデータ>,
    アニメーション一覧: Vec<アニメーションクリップ>,
}

pub(super) struct 描画対象版2 {
    識別子: 描画対象ID,
    所有チャンク: チャンク座標,
    ローカルからワールド: 変換<ローカル, ワールド>,
    形状: 形状版2,
    マテリアル: マテリアルデータ,
}

pub(super) enum 形状版2 {
    通常メッシュ(メッシュデータ),
    地形LODメッシュ群(地形LODメッシュ群),
}

impl シーン版2 {
    /// 参照ファイル一覧は読込器がファイルパスを足すため空で作る。
    pub(super) fn into最新(self) -> シーンデータ {
        シーンデータ::new(
            self.先頭の描画対象.into最新(),
            self.残りの描画対象一覧.into_iter().map(描画対象版2::into最新).collect(),
            Vec::new(),
            self.スキン,
            self.アニメーション一覧,
        )
    }
}

impl 描画対象版2 {
    fn into最新(self) -> 描画対象データ {
        描画対象データ::new(self.識別子, self.所有チャンク, self.ローカルからワールド, self.形状.into最新(), 材質集合::from単一材質(self.マテリアル))
    }
}

impl 形状版2 {
    fn into最新(self) -> 描画形状 {
        match self {
            Self::通常メッシュ(メッシュ) => 描画形状::通常メッシュ(メッシュ),
            Self::地形LODメッシュ群(群) => 描画形状::地形LODメッシュ群(群),
        }
    }

    pub(super) fn スキン頂点属性一覧(&self) -> Option<&Vec<crate::asset::スキン頂点属性def::スキン頂点属性>> {
        match self {
            Self::通常メッシュ(メッシュ) => メッシュ.スキン頂点属性一覧.as_ref(),
            Self::地形LODメッシュ群(_) => None,
        }
    }
}
