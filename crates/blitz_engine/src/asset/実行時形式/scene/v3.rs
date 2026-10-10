//! 版3のシーンと、最新版への変換。版3は形状の判別へインスタンス群を持つが、メッシュのプリミティブ列と描画対象の材質集合を持たない。
//! 版3専用の型を残して変換で最新版へ写すため、最新版の型に「版3にはこの欄が無い」という分岐が入り込まない。
//! メッシュは読み取りの時点で全インデックスを材質スロット0で塗る単一プリミティブへ写るため、この型が版で違えるのは材質の持ち方だけである。
//! 参照: `_doc/設計/アセット実行時形式.md`「シーン内容の版3」

#[path = "v3/read.rs"]
mod read;
#[cfg(test)]
#[path = "v3/write.rs"]
mod write;
#[cfg(test)]
#[path = "v3/変換tests.rs"]
mod 変換tests;

use blitz_math::{ローカル, ワールド, 変換};

use crate::asset::アニメーションクリップdef::アニメーションクリップ;
use crate::asset::シーンデータdef::シーンデータ;
use crate::asset::スキンデータdef::スキンデータ;
use crate::asset::マテリアルデータdef::マテリアルデータ;
use crate::asset::描画対象の識別子::描画対象ID;
use crate::asset::描画対象データdef::描画対象データ;
use crate::asset::描画形状def::描画形状;
use crate::asset::材質集合def::材質集合;
use crate::チャンク座標;

pub(super) use read::try_シーン内容を読む;

pub(super) struct シーン版3 {
    先頭の描画対象: 描画対象版3,
    残りの描画対象一覧: Vec<描画対象版3>,
    スキン: Option<スキンデータ>,
    アニメーション一覧: Vec<アニメーションクリップ>,
}

pub(super) struct 描画対象版3 {
    識別子: 描画対象ID,
    所有チャンク: チャンク座標,
    ローカルからワールド: 変換<ローカル, ワールド>,
    形状: 描画形状,
    マテリアル: マテリアルデータ,
}

impl シーン版3 {
    /// 参照ファイル一覧は読込器がファイルパスを足すため空で作る。
    pub(super) fn into最新(self) -> シーンデータ {
        シーンデータ::new(
            self.先頭の描画対象.into最新(),
            self.残りの描画対象一覧.into_iter().map(描画対象版3::into最新).collect(),
            Vec::new(),
            self.スキン,
            self.アニメーション一覧,
        )
    }
}

impl 描画対象版3 {
    /// 版3の単一マテリアルは、要素1件でスロット番号0の材質集合になる。
    fn into最新(self) -> 描画対象データ {
        描画対象データ::new(self.識別子, self.所有チャンク, self.ローカルからワールド, self.形状, 材質集合::from単一材質(self.マテリアル))
    }
}
