//! blitz_asset_compilerの回帰テストの置き場。
//!
//! 変わらない境界として宣言したクレートの中の項目(クレートの外から呼べる公開のAPIに加えて、次の項目の約束を変えない):
//! - 散布の配置の計算(`placement` の `try_calc配置列`・`orientation::calc天頂まわりの回転`・`orientation::calc地表法線へ倒した回転`、`出現割合の範囲::calc出現の割合`・`大きさの範囲::calc大きさ`): 同じ入力から同じ配置列を返し、個体をチャンクの内側の地表へ、範囲の両端を下限と上限とする線形の写しで置き、回転は単位クォータニオンで天頂を法線へ写す
//! - 頂点属性の補完(`loader::mesh` の `法線を埋める::法線を確定する`・`接線を埋める::接線を確定する`): 欠けた頂点属性を、作者の値を保ったまま、単位長で互いに直交する値で埋める
//! - テクスチャの符号化(`テクスチャの格納::ブロック圧縮` の `ブロックの符号化::ブロックの画素をbc1の8バイトへ符号化する`・`rgb565::RGB565の端点色` と、`縮小段の連鎖::符号値と線形値の対応表`): BC1の形式とsRGBの伝達関数というクレートの外の規則どおりに符号化する
//! - エディターチャンクソースの読み取り(`エディターチャンク` の `エディターチャンクソース`): エディターが書く形式版1から4のファイルを最新の値へ読み、不正な欄を型付きエラーで拒む
//! - 生成台帳の本文(`生成台帳def::生成台帳の本文def` の `生成台帳の本文`): 台帳のテキストの書式を変えず、組み立てたテキストを解析すると同じ中身に戻る

#[path = "テストツール/契約.rs"]
mod 契約;
#[path = "テストツール/往復.rs"]
mod 往復;
#[path = "テストツール/決定性.rs"]
mod 決定性;
#[path = "テストツール/法則.rs"]
mod 法則;

#[path = "テストツール/bc1の参照の復号器test準備.rs"]
pub(crate) mod bc1の参照の復号器test準備;
#[path = "テストツール/bc1の符号化test準備.rs"]
pub(crate) mod bc1の符号化test準備;
#[path = "テストツール/エディターチャンクソースtest準備.rs"]
pub(crate) mod エディターチャンクソースtest準備;
#[path = "テストツール/依存の内容ハッシュtest準備.rs"]
pub(crate) mod 依存の内容ハッシュtest準備;
#[path = "テストツール/地表層テクスチャ集test準備.rs"]
pub(crate) mod 地表層テクスチャ集test準備;
#[path = "テストツール/地表材質の重み格子test準備.rs"]
pub(crate) mod 地表材質の重み格子test準備;
#[path = "テストツール/密度場の散布test準備.rs"]
pub(crate) mod 密度場の散布test準備;
#[path = "テストツール/建物の格子のソースtest準備.rs"]
pub(crate) mod 建物の格子のソースtest準備;
#[path = "テストツール/接合点の宣言test準備.rs"]
pub(crate) mod 接合点の宣言test準備;
#[path = "テストツール/植生の原型test準備.rs"]
pub(crate) mod 植生の原型test準備;
#[path = "テストツール/生成台帳test準備.rs"]
pub(crate) mod 生成台帳test準備;
#[path = "テストツール/縁の一致test準備.rs"]
pub(crate) mod 縁の一致test準備;
#[path = "テストツール/縮小段test準備.rs"]
pub(crate) mod 縮小段test準備;
#[path = "テストツール/複数材質test準備.rs"]
pub(crate) mod 複数材質test準備;
#[path = "テストツール/試験置き場test準備.rs"]
pub(crate) mod 試験置き場test準備;
#[path = "テストツール/高さ場test準備.rs"]
pub(crate) mod 高さ場test準備;
