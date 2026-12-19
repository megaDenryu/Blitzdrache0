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
#[path = "asset/trsの成分kind.rs"]
mod trsの成分kind;
#[path = "asset/trsの成分ごとの組def.rs"]
mod trsの成分ごとの組def;
#[path = "asset/trsの成分の生成error.rs"]
mod trsの成分の生成error;
#[path = "asset/アセットメタデータdef.rs"]
mod アセットメタデータdef;
#[path = "asset/アニメーションクリップdef.rs"]
mod アニメーションクリップdef;
#[path = "asset/アニメーションクリップの生成error.rs"]
mod アニメーションクリップの生成error;
#[path = "asset/カタログ項目def.rs"]
mod カタログ項目def;
#[path = "asset/キーフレームのチャンネル.rs"]
mod キーフレームのチャンネル;
#[path = "asset/キーフレームのチャンネルの生成error.rs"]
mod キーフレームのチャンネルの生成error;
#[path = "asset/クリップの中の時刻def.rs"]
mod クリップの中の時刻def;
#[path = "asset/クリップの時刻の範囲def.rs"]
mod クリップの時刻の範囲def;
#[path = "asset/シーンデータdef.rs"]
mod シーンデータdef;
#[path = "asset/ジョイントの生成error.rs"]
mod ジョイントの生成error;
#[path = "asset/スキンデータdef.rs"]
mod スキンデータdef;
#[path = "asset/スキン頂点属性def.rs"]
mod スキン頂点属性def;
#[path = "asset/スケールのチャンネルの値.rs"]
mod スケールのチャンネルの値;
#[path = "asset/チャンネルの値def.rs"]
mod チャンネルの値def;
#[path = "asset/テクスチャの格納.rs"]
pub mod テクスチャの格納;
#[path = "asset/テクスチャデータdef.rs"]
mod テクスチャデータdef;
#[path = "asset/マテリアルデータdef.rs"]
mod マテリアルデータdef;
#[path = "asset/メッシュの形の確認.rs"]
mod メッシュの形の確認;
#[path = "asset/メッシュデータdef.rs"]
mod メッシュデータdef;
#[path = "asset/メッシュプリミティブdef.rs"]
mod メッシュプリミティブdef;
#[path = "asset/メッシュ頂点属性def.rs"]
mod メッシュ頂点属性def;
#[path = "asset/メッシュ頂点属性の生成error.rs"]
mod メッシュ頂点属性の生成error;
#[path = "asset/世界の由来def.rs"]
mod 世界の由来def;
#[path = "asset/共通の区間の式kind.rs"]
mod 共通の区間の式kind;
#[path = "asset/回転のチャンネルの値.rs"]
mod 回転のチャンネルの値;
#[path = "asset/地形詳細段のメッシュ群.rs"]
mod 地形詳細段のメッシュ群;
#[path = "asset/声の素材の識別子def.rs"]
mod 声の素材の識別子def;
#[path = "asset/実行時アセットのパスの宣言.rs"]
mod 実行時アセットのパスの宣言;
#[path = "asset/実行時カタログのread_error.rs"]
mod 実行時カタログのread_error;
#[path = "asset/実行時カタログのファイルdef.rs"]
mod 実行時カタログのファイルdef;
#[path = "asset/実行時シーンのread_error.rs"]
mod 実行時シーンのread_error;
#[path = "asset/実行時シーンのファイルdef.rs"]
mod 実行時シーンのファイルdef;
#[path = "asset/実行時形式.rs"]
pub(crate) mod 実行時形式;
#[path = "asset/実行時形式のファイルdef.rs"]
mod 実行時形式のファイルdef;
#[path = "asset/実行用のキーdef.rs"]
mod 実行用のキーdef;
#[path = "asset/実行用プレハブdef.rs"]
mod 実行用プレハブdef;
#[path = "asset/平行移動のチャンネルの値.rs"]
mod 平行移動のチャンネルの値;
#[path = "asset/掌の向きdef.rs"]
mod 掌の向きdef;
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
#[path = "asset/材質集合の生成error.rs"]
mod 材質集合の生成error;
#[path = "asset/秒で書いたキーの列からの生成error.rs"]
mod 秒で書いたキーの列からの生成error;
#[path = "asset/秒で書いたキーの列の変換.rs"]
mod 秒で書いたキーの列の変換;
#[path = "asset/秒で書いたチャンネルdef.rs"]
mod 秒で書いたチャンネルdef;
#[path = "asset/頂点の接線def.rs"]
mod 頂点の接線def;
#[path = "asset/頂点の接線の生成error.rs"]
mod 頂点の接線の生成error;
#[path = "asset/骨格の実行用の形def.rs"]
mod 骨格の実行用の形def;
#[path = "asset/高さ場の標本数def.rs"]
mod 高さ場の標本数def;
pub use catalog::{カタログ, ファイルに書くカタログ};
pub use id::{アセットID, アセットIDの生成Error};
pub use instance::{インスタンス群, インスタンス群の生成Error, チャンクの基準原点からの許容メートル, 個体配置, 原型, 境界球, 群境界, 軸平行包囲領域};
pub use joint::ジョイント;
pub use pbr_material_data::{材質特徴集合, 金属粗さの物理ベース材質データ};
pub use static_trs::静的TRS;
pub use trsの成分kind::TRSの成分Kind;
pub use trsの成分ごとの組def::{TRSの成分ごとの組, ジョイントのキーの組, ジョイントの秒で書いたチャンネル, ジョイントアニメーションチャンネル};
pub use trsの成分の生成error::TRSの成分の生成Error;
pub use アセットメタデータdef::アセットメタデータ;
pub use アニメーションクリップdef::アニメーションクリップ;
pub use アニメーションクリップの生成error::アニメーションクリップの生成Error;
pub use カタログ項目def::カタログ項目;
pub use キーフレームのチャンネル::チャンネル;
pub use キーフレームのチャンネルの生成error::チャンネルの生成Error;
pub use クリップの中の時刻def::{クリップの中の時刻, クリップの中の時刻の生成Error};
pub use クリップの時刻の範囲def::{クリップの時刻の範囲, クリップの時刻の範囲の生成Error};
pub use シーンデータdef::シーンデータ;
pub use ジョイントの生成error::ジョイントの生成Error;
pub use スキンデータdef::スキンデータ;
pub use スキン頂点属性def::スキン頂点属性;
pub use チャンネルの値def::チャンネルの値;
pub use テクスチャデータdef::テクスチャデータ;
pub use マテリアルデータdef::{マテリアルデータ, 地表の層の重ね合わせデータ, 地表の層の重ね合わせデータの生成Error};
pub use メッシュデータdef::メッシュデータ;
pub use メッシュプリミティブdef::メッシュプリミティブ;
pub use メッシュ頂点属性def::メッシュ頂点属性;
pub use メッシュ頂点属性の生成error::メッシュ頂点属性の生成Error;
pub use 世界の由来def::{世界の乱数の種, 世界の生成器のバージョン, 世界の由来};
pub use 共通の区間の式kind::共通の区間の式Kind;
pub use 地形詳細段のメッシュ群::{地形LODメッシュ群, 地形LODメッシュ群の生成Error};
pub use 声の素材の識別子def::声の素材の識別子;
pub use 実行時アセットのパスの宣言::{実行時アセットのパス, 生成物のファイル名の雛形};
pub use 実行時カタログのread_error::実行時カタログのreadError;
pub use 実行時カタログのファイルdef::実行時カタログのファイル;
pub use 実行時シーンのread_error::実行時シーンのreadError;
pub use 実行時シーンのファイルdef::{実行時シーンのファイル, 実行時シーンの内容};
pub(crate) use 実行時形式::メッシュ要素のバイト長;
pub use 実行時形式::{
    try_カタログを実行時形式へ格納する, try_シーンを実行時形式へ格納する, try_チャンク目録を実行時形式へ格納する, try_実行時アセットを格納する, try_実行時アセットを開く, try_実行時形式からカタログを読む, try_実行時形式からシーンを読む,
    try_実行時形式からチャンク目録を読む, try_実行時形式から音の波形を読む, try_実行時形式から高さ場を読む, try_音の波形を実行時形式へ格納する, try_高さ場を実行時形式へ格納する, アセットの実行時形式の読み書きError, アセット形式のバージョン,
    アニメーションの読み書きError, カタログ内容の読み書きError, シーン内容の読み書きError, スキンの読み書きError, チャンク目録の実行時形式の読み書きError, バイト列の読み書きError, メッシュの読み書きError, 共通ヘッダーの読み書きError, 実行時アセット, 実行時アセットKind,
    描画対象の読み書きError, 材質の読み書きError, 材質割当の確認Error, 音の波形の実行時形式の読み書きError, 高さ場の実行時形式の読み書きError,
};
pub use 実行時形式::{try_プレハブを実行時形式へ格納する, try_実行時形式からプレハブを読む, プレハブの実行時形式の読み書きError};
pub use 実行時形式::{try_実行時形式から骨格を読む, try_骨格を実行時形式へ格納する, 骨格の実行時形式の読み書きError};
pub use 実行時形式のファイルdef::*;
pub use 実行用のキーdef::実行用のキー;
pub use 実行用プレハブdef::{
    アセットの識別子の表記, インスタンスの識別子の番号, スキンの頂点の重み, テクスチャの添字, プレハブで描く物, プレハブの材質, プレハブの生成Error, メッシュの添字, 元のゲームオブジェクトの番号, 元のゲームオブジェクトへの経路, 動く部分木の根,
    実行用プレハブ, 材質の添字, 根のワールド変換を計算した実行用プレハブ, 根の添字, 骨4本までの重み, 骨格の添字, 骨格への参照, 骨格への参照の表, 容量のメタデータの計算Error,
};
pub use 掌の向きdef::従法線の向きKind;
pub use 描画対象の識別子::描画対象ID;
pub use 描画対象データdef::描画対象データ;
pub use 描画形状def::描画形状;
pub use 材質スロットの識別子::材質スロットID;
pub use 材質スロット割当def::材質スロット割当;
pub use 材質集合def::材質集合;
pub use 材質集合の生成error::材質集合の生成Error;
pub use 秒で書いたキーの列からの生成error::秒で書いたキーの列からの生成Error;
pub use 秒で書いたチャンネルdef::{秒で書いたキーの補間, 秒で書いたチャンネル};
pub use 頂点の接線def::頂点の接線;
pub use 頂点の接線の生成error::頂点の接線の生成Error;
pub use 骨格の実行用の形def::{クリップの番号, 番号付きの関節, 番号付きクリップ, 骨の番号, 骨格の実行用の形, 骨格の実行用の形の生成Error};
pub use 高さ場の標本数def::高さ場の標本数;
