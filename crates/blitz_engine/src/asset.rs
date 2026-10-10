#[path = "asset/catalog.rs"]
mod catalog;
#[path = "asset/id.rs"]
mod id;
#[path = "asset/instance.rs"]
mod instance;
#[path = "asset/joint.rs"]
mod joint;
#[path = "asset/pbr_material_data.rs"]
mod pbr_material_data;
#[path = "asset/static_trs.rs"]
mod static_trs;
#[path = "asset/アセットメタデータdef.rs"]
mod アセットメタデータdef;
#[path = "asset/アニメーションクリップdef.rs"]
mod アニメーションクリップdef;
#[path = "asset/カタログ項目def.rs"]
mod カタログ項目def;
#[path = "asset/キーフレームのチャンネル.rs"]
mod キーフレームのチャンネル;
#[path = "asset/シーンデータdef.rs"]
mod シーンデータdef;
#[path = "asset/ジョイントアニメーションチャンネルdef.rs"]
mod ジョイントアニメーションチャンネルdef;
#[path = "asset/スキンデータdef.rs"]
mod スキンデータdef;
#[path = "asset/スキン頂点属性def.rs"]
mod スキン頂点属性def;
#[path = "asset/テクスチャの格納.rs"]
pub mod テクスチャの格納;
#[path = "asset/テクスチャデータdef.rs"]
mod テクスチャデータdef;
#[path = "asset/マテリアルデータdef.rs"]
mod マテリアルデータdef;
#[path = "asset/メッシュデータdef.rs"]
mod メッシュデータdef;
#[path = "asset/メッシュプリミティブdef.rs"]
mod メッシュプリミティブdef;
#[path = "asset/メッシュ頂点属性def.rs"]
mod メッシュ頂点属性def;
#[path = "asset/世界の由来def.rs"]
mod 世界の由来def;
#[path = "asset/地形詳細段のメッシュ群.rs"]
mod 地形詳細段のメッシュ群;
#[cfg(test)]
#[path = "asset/実行時の高さ場tests.rs"]
mod 実行時の高さ場tests;
#[path = "asset/実行時アセットのパスの宣言.rs"]
mod 実行時アセットのパスの宣言;
#[cfg(test)]
#[path = "asset/実行時カタログtests.rs"]
mod 実行時カタログtests;
#[cfg(test)]
#[path = "asset/実行時カタログのエラーtests.rs"]
mod 実行時カタログのエラーtests;
#[path = "asset/実行時カタログのファイルdef.rs"]
mod 実行時カタログのファイルdef;
#[path = "asset/実行時カタログの読み込みerrordef.rs"]
mod 実行時カタログの読み込みerrordef;
#[cfg(test)]
#[path = "asset/実行時シーンtests.rs"]
pub(crate) mod 実行時シーンtests;
#[cfg(test)]
#[path = "asset/実行時シーンのインスタンス群tests.rs"]
mod 実行時シーンのインスタンス群tests;
#[path = "asset/実行時シーンのファイルdef.rs"]
mod 実行時シーンのファイルdef;
#[cfg(test)]
#[path = "asset/実行時シーンのファイルtests.rs"]
mod 実行時シーンのファイルtests;
#[cfg(test)]
#[path = "asset/実行時シーンの地形tests.rs"]
mod 実行時シーンの地形tests;
#[cfg(test)]
#[path = "asset/実行時シーンの複数材質tests.rs"]
pub(crate) mod 実行時シーンの複数材質tests;
#[path = "asset/実行時シーンの読み込みerrordef.rs"]
mod 実行時シーンの読み込みerrordef;
#[cfg(test)]
#[path = "asset/実行時チャンク目録tests.rs"]
mod 実行時チャンク目録tests;
#[path = "asset/実行時形式.rs"]
pub(crate) mod 実行時形式;
#[cfg(test)]
#[path = "asset/実行時形式tests.rs"]
mod 実行時形式tests;
#[path = "asset/実行時形式のファイルdef.rs"]
mod 実行時形式のファイルdef;
#[path = "asset/描画対象の識別子.rs"]
mod 描画対象の識別子;
#[path = "asset/描画対象データdef.rs"]
mod 描画対象データdef;
#[path = "asset/描画形状def.rs"]
mod 描画形状def;
#[path = "asset/材質スロットの識別子.rs"]
mod 材質スロットの識別子;
#[path = "asset/材質スロット割当def.rs"]
mod 材質スロット割当def;
#[path = "asset/材質集合def.rs"]
mod 材質集合def;
#[path = "asset/材質集合の生成errordef.rs"]
mod 材質集合の生成errordef;
#[path = "asset/補間方式.rs"]
mod 補間方式;
#[path = "asset/高さ場の標本数def.rs"]
mod 高さ場の標本数def;
pub use catalog::{カタログ, ファイルに書くカタログ};
pub use id::{アセットID, アセットIDの生成Error};
pub use instance::{インスタンス群, インスタンス群の生成Error, チャンクの基準原点からの許容メートル, 個体配置, 原型, 境界球, 群境界, 軸平行包囲領域};
pub use joint::ジョイント;
pub use pbr_material_data::{材質特徴集合, 金属粗さPBRデータ};
pub use static_trs::静的TRS;
pub use アセットメタデータdef::アセットメタデータ;
pub use アニメーションクリップdef::アニメーションクリップ;
pub use カタログ項目def::カタログ項目;
pub use キーフレームのチャンネル::チャンネル;
pub use シーンデータdef::シーンデータ;
pub use ジョイントアニメーションチャンネルdef::ジョイントアニメーションチャンネル;
pub use スキンデータdef::スキンデータ;
pub use スキン頂点属性def::スキン頂点属性;
pub use テクスチャデータdef::テクスチャデータ;
pub use マテリアルデータdef::{マテリアルデータ, 地表の層の重ね合わせデータ, 地表の層の重ね合わせデータの生成Error};
pub use メッシュデータdef::メッシュデータ;
pub use メッシュプリミティブdef::メッシュプリミティブ;
pub use メッシュ頂点属性def::メッシュ頂点属性;
pub use 世界の由来def::{世界の乱数の種, 世界の生成器の版, 世界の由来};
pub use 地形詳細段のメッシュ群::{地形LODメッシュ群, 地形LODメッシュ群の生成Error};
pub use 実行時アセットのパスの宣言::{実行時アセットのパス, 生成物のファイル名の雛形};
pub use 実行時カタログのファイルdef::実行時カタログのファイル;
pub use 実行時カタログの読み込みerrordef::実行時カタログの読み込みError;
pub use 実行時シーンのファイルdef::{実行時シーンのファイル, 実行時シーンの内容};
pub use 実行時シーンの読み込みerrordef::実行時シーンの読み込みError;
pub(crate) use 実行時形式::メッシュ要素のバイト長;
pub use 実行時形式::{
    try_カタログを実行時形式へ格納する, try_シーンを実行時形式へ格納する, try_チャンク目録を実行時形式へ格納する, try_実行時アセットを格納する, try_実行時アセットを開く, try_実行時形式からカタログを読む, try_実行時形式からシーンを読む,
    try_実行時形式からチャンク目録を読む, try_実行時形式から高さ場を読む, try_高さ場を実行時形式へ格納する, アセットの実行時形式の読み書きError, アセット形式版, 実行時アセット, 実行時アセットKind, 材質割当の確認Error,
    高さ場の実行時形式の読み書きError,
};
pub use 実行時形式のファイルdef::*;
pub use 描画対象の識別子::描画対象ID;
pub use 描画対象データdef::描画対象データ;
pub use 描画形状def::描画形状;
pub use 材質スロットの識別子::材質スロットID;
pub use 材質スロット割当def::材質スロット割当;
pub use 材質集合def::材質集合;
pub use 材質集合の生成errordef::材質集合の生成Error;
pub use 補間方式::補間Kind;
pub use 高さ場の標本数def::高さ場の標本数;
