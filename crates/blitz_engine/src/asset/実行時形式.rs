//! @explain アセット実行時形式の共通ヘッダーと確認済みの読み取り結果。
//! 形式版の列挙は`アセット形式のバージョンdef`が、種別の列挙は`実行時アセットの種別`が持つ。

#[path = "実行時形式/catalog.rs"]
pub(crate) mod catalog;
#[path = "実行時形式/error.rs"]
mod error;
#[path = "実行時形式/header.rs"]
mod header;
#[path = "実行時形式/scene.rs"]
pub(crate) mod scene;
#[path = "実行時形式/アセット形式のバージョンdef.rs"]
mod アセット形式のバージョンdef;
#[path = "実行時形式/カタログ内容の読み書きerror.rs"]
mod カタログ内容の読み書きerror;
#[path = "実行時形式/チャンク目録の実行時形式の読み書きerror.rs"]
mod チャンク目録の実行時形式の読み書きerror;
#[path = "実行時形式/チャンク目録の版3.rs"]
mod チャンク目録の版3;
#[path = "実行時形式/バイト列の読み書きerror.rs"]
mod バイト列の読み書きerror;
#[path = "実行時形式/プレハブの版4.rs"]
mod プレハブの版4;
#[path = "実行時形式/共通ヘッダーの読み書きerror.rs"]
mod 共通ヘッダーの読み書きerror;
#[path = "実行時形式/地表層テクスチャ集の実行時形式の読み書きerror.rs"]
mod 地表層テクスチャ集の実行時形式の読み書きerror;
#[path = "実行時形式/地表層テクスチャ集の版1.rs"]
mod 地表層テクスチャ集の版1;
#[path = "実行時形式/実行時アセットの種別.rs"]
mod 実行時アセットの種別;
#[path = "実行時形式/材質割当の確認error.rs"]
mod 材質割当の確認error;
#[path = "実行時形式/音の波形の実行時形式の読み書きerror.rs"]
mod 音の波形の実行時形式の読み書きerror;
#[path = "実行時形式/音の波形の版1.rs"]
mod 音の波形の版1;
#[path = "実行時形式/骨格の版1.rs"]
mod 骨格の版1;
#[path = "実行時形式/高さ場の実行時形式の読み書きerror.rs"]
mod 高さ場の実行時形式の読み書きerror;
#[path = "実行時形式/高さ場の版1.rs"]
mod 高さ場の版1;

pub use catalog::{try_カタログを実行時形式へ格納する, try_実行時形式からカタログを読む};
pub use error::アセットの実行時形式の読み書きError;
pub use header::{try_実行時アセットを格納する, try_実行時アセットを開く};
pub(crate) use scene::メッシュ要素のバイト長;
pub use scene::{
    try_シーンを実行時形式へ格納する, try_実行時形式からシーンを読む, アニメーションの読み書きError, シーン内容の読み書きError, スキンの読み書きError, メッシュの読み書きError, 描画対象の読み書きError, 材質の読み書きError
};
pub use アセット形式のバージョンdef::アセット形式のバージョン;
pub use カタログ内容の読み書きerror::カタログ内容の読み書きError;
pub use チャンク目録の実行時形式の読み書きerror::チャンク目録の実行時形式の読み書きError;
pub use チャンク目録の版3::{try_チャンク目録を実行時形式へ格納する, try_実行時形式からチャンク目録を読む};
pub use バイト列の読み書きerror::バイト列の読み書きError;
pub use プレハブの版4::{try_プレハブを実行時形式へ格納する, try_実行時形式からプレハブを読む, プレハブの実行時形式の読み書きError};
pub use 共通ヘッダーの読み書きerror::共通ヘッダーの読み書きError;
pub use 地表層テクスチャ集の実行時形式の読み書きerror::地表層テクスチャ集の実行時形式の読み書きError;
pub use 地表層テクスチャ集の版1::{try_地表層テクスチャ集を実行時形式へ格納する, try_実行時形式から地表層テクスチャ集を読む};
pub use 実行時アセットの種別::実行時アセットKind;
pub use 材質割当の確認error::材質割当の確認Error;
pub use 音の波形の実行時形式の読み書きerror::音の波形の実行時形式の読み書きError;
pub use 音の波形の版1::{try_実行時形式から音の波形を読む, try_音の波形を実行時形式へ格納する};
pub use 骨格の版1::{try_実行時形式から骨格を読む, try_骨格を実行時形式へ格納する, 骨格の実行時形式の読み書きError};
pub use 高さ場の実行時形式の読み書きerror::高さ場の実行時形式の読み書きError;
pub use 高さ場の版1::{try_実行時形式から高さ場を読む, try_高さ場を実行時形式へ格納する};

pub(super) const ヘッダー長: usize = 24;
pub(super) const 固定識別値: [u8; 8] = *b"BLITZAST";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 実行時アセット<'a> {
    pub 形式版: アセット形式のバージョン,
    pub 種別: 実行時アセットKind,
    pub 内容: &'a [u8],
}
