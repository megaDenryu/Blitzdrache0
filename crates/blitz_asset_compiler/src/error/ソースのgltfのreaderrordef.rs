//! glTFのソースをカタログから引いて読み、検証済みのエンジンの値へ変える段(`loader`)が返す失敗。
//!
//! アセットコンパイル全体の語彙から分けるのは、これらの失敗を作る場所が`loader`の中に限られ、
//! 呼び出し側は選択肢で処理を分けず上へ渡すだけであるため、親の語彙へ並べると読み取りを触らない読み手にも20を超える選択肢が見えるからである。

use thiserror::Error;

use super::{ソースのglTFのparseError, ソースのglTFの値の確認Error, ソースのファイルのreadError, テクスチャの格納のコンパイルError, 植生の配置のコンパイルError};
use crate::loader::画像の復号::画像の復号Error;
use blitz_engine::アセットID;

#[derive(Debug, Error)]
pub enum ソースのglTFのreadError {
    #[error("カタログに未登録のアセットID: {0}")]
    カタログ未登録(アセットID),
    #[error("ファイル読込に失敗した: {0}")]
    ファイル読込失敗(#[from] ソースのファイルのreadError),
    #[error("glTFの解析に失敗した: {0}")]
    解析失敗(#[from] ソースのglTFのparseError),
    #[error("テクスチャ{テクスチャ番号}の画像デコードに失敗した: {原因}")]
    画像デコード失敗 {
        テクスチャ番号: usize,
        #[source]
        原因: 画像の復号Error,
    },
    #[error(transparent)]
    値の確認不正(#[from] ソースのglTFの値の確認Error),
    #[error("glTFにメッシュが無い")]
    メッシュなし,
    #[error("メッシュにプリミティブが無い")]
    プリミティブなし,
    #[error("プリミティブに頂点位置(POSITION)が無い")]
    頂点位置なし,
    #[error("未対応のバッファ形式(data URI等)")]
    未対応バッファ形式,
    #[error("未対応の画像形式(data URI等)")]
    未対応画像形式,
    #[error("スキン付きプリミティブにJOINTS_0またはWEIGHTS_0が無い")]
    スキン頂点属性なし,
    #[error("CUBICSPLINE補間は未対応(判断42のスコープ外)")]
    補間CUBICSPLINE未対応,
    #[error("glTFの頂点属性を作れなかった: {0}")]
    頂点属性不正(#[from] blitz_engine::メッシュ頂点属性の生成Error),
    #[error("glTFのバインド時姿勢を作れなかった: {0}")]
    バインド時姿勢不正(#[from] blitz_engine::TRSの成分の生成Error),
    #[error("glTFのキーフレームの値を作れなかった: {0}")]
    キーフレームの値不正(blitz_engine::TRSの成分の生成Error),
    #[error("glTFのジョイントを作れなかった: {0}")]
    ジョイント不正(#[from] blitz_engine::ジョイントの生成Error),
    #[error("glTFのアニメーションクリップを作れなかった: {0}")]
    アニメーションクリップ不正(#[from] blitz_engine::アニメーションクリップの生成Error),
    #[error("glTFのアニメーションチャンネルを作れなかった: {0}")]
    アニメーションチャンネル不正(#[from] blitz_engine::チャンネルの生成Error),
    #[error("glTFの単位の量を作れなかった: {0}")]
    単位の量不正(#[from] blitz_math::単位の量の生成Error),
    #[error("材質集合の組み立てに失敗した: {0}")]
    材質集合失敗(#[from] blitz_engine::材質集合の生成Error),
    #[error("プリミティブのマテリアルが材質スロットの語彙に無い")]
    材質スロット未登録, // 語彙は走査から作るため、走査に含めたプリミティブは必ず引ける
    #[error("部品のglTFがメッシュを1つも持たない")]
    部品にメッシュが1つも無い, // 入力契約はメッシュを段の列として読むため段を1つも持てない
    #[error(transparent)]
    テクスチャの格納不正(#[from] テクスチャの格納のコンパイルError),
    #[error(transparent)]
    原型の検査不正(#[from] 植生の配置のコンパイルError),
}
