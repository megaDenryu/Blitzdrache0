//! @explain @contract @see glTF の取り込み(ネイティブ版エディターの層5のうち、画面を持たない側)。
//!
//! glTF のバイト列(`.glb` と `.gltf`)と、外部の参照の中身から、シーンのノードの木を、継ぎ目をまとめたメッシュ・材質・画像の材料と一緒に、ゲームオブジェクトの部分木の材料にする。
//! 読みは2段階である。1段階目の `読んだglTF` は、バイト列を読んで壊れたファイルと必須の拡張を断り、外部の参照の一覧を返す。2段階目は、呼び出し側が読んだ参照の中身の表を受けて、中間の形(クレートの中だけに見せる)を作る。
//! ファイルシステムにも画面にも描画にも触らない。ファイルを選んで読むのは、このクレートの外である。モデル編集のコアとプレハブのコアは glTF を知らず、このクレートからだけ依存される。
//!
//! 注意: このクレートは画面も描画も egui もゲームのコードも知らない。直接の依存の向きは `xtask/src/conform/依存の白リスト/ledger.rs` の白リストによって機械的に強制される。
//! 参照: `_doc/設計/glTFの取り込みの実装の設計.md`、`_doc/設計/パーツとゲームの物の木.md` の判断7・判断8。

#![forbid(unsafe_code)]

#[path = "シーンの取り込みerror.rs"]
mod シーンの取り込みerror;
#[path = "シーンの木のread_error.rs"]
mod シーンの木のread_error;
#[path = "シーンの木の走査器def.rs"]
mod シーンの木の走査器def;
#[path = "ノードの到達範囲def.rs"]
mod ノードの到達範囲def;
#[path = "ノードの持ち込みの組み立てdef.rs"]
mod ノードの持ち込みの組み立てdef;
#[path = "ノードの材料def.rs"]
mod ノードの材料def;
#[path = "ノードの番号def.rs"]
mod ノードの番号def;
#[path = "ノードの行列def.rs"]
mod ノードの行列def;
#[path = "ノードの親def.rs"]
mod ノードの親def;
#[path = "ファイル全体の知らせ.rs"]
mod ファイル全体の知らせ;
#[path = "メッシュのread_error.rs"]
mod メッシュのread_error;
#[path = "メッシュの組み立て器def.rs"]
mod メッシュの組み立て器def;
#[path = "メッシュの読み込み器def.rs"]
mod メッシュの読み込み器def;
#[path = "三角形def.rs"]
mod 三角形def;
#[path = "三角形の並べ方.rs"]
mod 三角形の並べ方;
#[path = "中間の形の組み立てdef.rs"]
mod 中間の形の組み立てdef;
#[path = "仕上がったメッシュdef.rs"]
mod 仕上がったメッシュdef;
#[path = "使うデータdef.rs"]
mod 使うデータdef;
#[path = "参照の種類def.rs"]
mod 参照の種類def;
#[path = "取り込みのコマンドの生成error.rs"]
mod 取り込みのコマンドの生成error;
#[path = "取り込みのコマンドの組み立てdef.rs"]
mod 取り込みのコマンドの組み立てdef;
#[path = "取り込みの知らせdef.rs"]
mod 取り込みの知らせdef;
#[path = "取り込みの知らせの文.rs"]
mod 取り込みの知らせの文;
#[path = "取り込みの結果def.rs"]
mod 取り込みの結果def;
#[path = "取り込むgltfのparse_error.rs"]
mod 取り込むgltfのparse_error;
#[path = "取り込んだ中間の形def.rs"]
mod 取り込んだ中間の形def;
#[path = "名前の直し.rs"]
mod 名前の直し;
#[path = "基本色の画像の選び方.rs"]
mod 基本色の画像の選び方;
#[path = "外部の参照def.rs"]
mod 外部の参照def;
#[path = "外部の参照の中身map.rs"]
mod 外部の参照の中身map;
#[path = "外部の参照の解決error.rs"]
mod 外部の参照の解決error;
#[path = "形の収集器def.rs"]
mod 形の収集器def;
#[path = "形の持ち込みの組み立てdef.rs"]
mod 形の持ち込みの組み立てdef;
#[path = "形の材料def.rs"]
mod 形の材料def;
#[path = "形の材料の番号def.rs"]
mod 形の材料の番号def;
#[path = "形の材料の組み立てdef.rs"]
mod 形の材料の組み立てdef;
#[path = "捨てた頂点の属性kind.rs"]
mod 捨てた頂点の属性kind;
#[path = "書かれた参照def.rs"]
mod 書かれた参照def;
#[path = "材質と画像の収集器def.rs"]
mod 材質と画像の収集器def;
#[path = "材質のread_error.rs"]
mod 材質のread_error;
#[path = "材質の持ち込みの組み立てdef.rs"]
mod 材質の持ち込みの組み立てdef;
#[path = "材質の捨てた欄kind.rs"]
mod 材質の捨てた欄kind;
#[path = "材質の材料def.rs"]
mod 材質の材料def;
#[path = "材質の材料の番号def.rs"]
mod 材質の材料の番号def;
#[path = "画像のバイト列の解決器def.rs"]
mod 画像のバイト列の解決器def;
#[path = "画像の持ち込みの組み立てdef.rs"]
mod 画像の持ち込みの組み立てdef;
#[path = "画像の材料def.rs"]
mod 画像の材料def;
#[path = "画像の材料の番号def.rs"]
mod 画像の材料の番号def;
#[path = "知らせの収集器def.rs"]
mod 知らせの収集器def;
#[path = "解決したバッファdef.rs"]
mod 解決したバッファdef;
#[path = "読んだgltfdef.rs"]
mod 読んだgltfdef;
#[path = "読んだノードdef.rs"]
mod 読んだノードdef;
#[path = "読んだプリミティブdef.rs"]
mod 読んだプリミティブdef;
#[path = "識別子の起点def.rs"]
mod 識別子の起点def;
#[path = "鏡写しの偶奇def.rs"]
mod 鏡写しの偶奇def;

pub use シーンの取り込みerror::シーンの取り込みError;
pub use シーンの木のread_error::シーンの木のreadError;
pub use メッシュのread_error::メッシュのreadError;
pub use 取り込みのコマンドの生成error::取り込みのコマンドの生成Error;
pub use 取り込みの知らせdef::取り込みの知らせ;
pub use 取り込みの結果def::取り込みの結果;
pub use 取り込むgltfのparse_error::取り込むglTFのparseError;
pub use 外部の参照def::外部の参照;
pub use 外部の参照の中身map::外部の参照の中身Map;
pub use 外部の参照の解決error::外部の参照の解決Error;
pub use 捨てた頂点の属性kind::捨てた頂点の属性Kind;
pub use 材質のread_error::材質のreadError;
pub use 材質の捨てた欄kind::材質の捨てた欄Kind;
pub use 読んだgltfdef::読んだglTF;

pub(crate) use シーンの木の走査器def::シーンの木の走査器;
pub(crate) use ノードの到達範囲def::ノードの到達範囲;
pub(crate) use ノードの持ち込みの組み立てdef::ノードの持ち込みの組み立て;
pub(crate) use ノードの材料def::ノードの材料;
pub(crate) use ノードの番号def::ノードの番号;
pub(crate) use ノードの行列def::ノードの行列;
pub(crate) use ノードの親def::ノードの親;
pub(crate) use メッシュの組み立て器def::メッシュの組み立て器;
pub(crate) use メッシュの読み込み器def::メッシュの読み込み器;
pub(crate) use 三角形def::三角形;
pub(crate) use 三角形の並べ方::三角形を作れる形式か;
pub(crate) use 中間の形の組み立てdef::中間の形の組み立て;
pub(crate) use 仕上がったメッシュdef::仕上がったメッシュ;
pub(crate) use 使うデータdef::使うデータ;
pub(crate) use 参照の種類def::参照の種類;
pub(crate) use 取り込みのコマンドの組み立てdef::取り込みのコマンドの組み立て;
pub(crate) use 取り込んだ中間の形def::取り込んだ中間の形;
pub(crate) use 基本色の画像の選び方::取り込む基本色の画像;
pub(crate) use 形の収集器def::形の収集器;
pub(crate) use 形の持ち込みの組み立てdef::形の持ち込みの組み立て;
pub(crate) use 形の材料def::形の材料;
pub(crate) use 形の材料の番号def::形の材料の番号;
pub(crate) use 形の材料の組み立てdef::形の材料の組み立て;
pub(crate) use 書かれた参照def::書かれた参照;
pub(crate) use 材質と画像の収集器def::材質と画像の収集器;
pub(crate) use 材質の持ち込みの組み立てdef::材質の持ち込みの組み立て;
pub(crate) use 材質の材料def::材質の材料;
pub(crate) use 材質の材料の番号def::材質の材料の番号;
pub(crate) use 画像のバイト列の解決器def::画像のバイト列の解決器;
pub(crate) use 画像の持ち込みの組み立てdef::画像の持ち込みの組み立て;
pub(crate) use 画像の材料def::画像の材料;
pub(crate) use 画像の材料の番号def::画像の材料の番号;
pub(crate) use 知らせの収集器def::知らせの収集器;
pub(crate) use 解決したバッファdef::解決したバッファ;
pub(crate) use 読んだノードdef::読んだノード;
pub(crate) use 読んだプリミティブdef::読んだプリミティブ;
pub(crate) use 識別子の起点def::識別子の起点;
pub(crate) use 鏡写しの偶奇def::鏡写しの偶奇;
