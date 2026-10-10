//! 検収の共通語彙: 61のコマンドが「blitz_appを起こして絵と報告を読む」ときに共通で使う型の集まり。
//!
//! 層と依存の向きを先に決める。ここはコマンドを1つも知らず、コマンドの側だけがここを知る。
//! この向きを守ると、器を直したときに直る範囲がコマンド全部になり、コマンドを足しても器は動かない。
//!
//! 器を1箇所に置くのは、同じ3手(起動する・検証層の指摘が零であることを確かめる・読み戻す)を
//! コマンドごとに書き直していたためである。実測では、寸法とRGBA8を持つ構造体が11のファイルで別々に定義され、
//! 画素を読むメソッドが10回書き直されていた。同じ手順の写しが増えると、読み戻しの書式が変わったときに
//! 直し漏れた入口だけが静かに壊れる。
//!
//! 誤りの型は`error`、読み戻した絵は`readback_image`、明るさの圧縮を通す前の絵は`readback_hdr_image`、
//! その置き場は`readback_dump`、
//! 書き出された寸法の読み取りは`readback_size`、報告の1行と区画は`report_line`と`report_section`、
//! アプリが読む実行時形式の置き場は`runtime_asset_root`、アプリの終了時報告は`exit_report`、
//! 起こし方の文字列は`app_executable`、1回ぶんの起動の組み立てと実行は`app_launch`、
//! 起動へ渡すシーンは`scene_name`、枚数は`frame_count`、それらと選択肢を束ねた指定は`launch_specification`、
//! 判定を名指す名前とその名前が課す比べは`judgment_name`が、判定が比べる値は`judgment_value`が、
//! 画像の寸法と画素の位置は`pixel_geometry`が、画素の数どうしの比は`pixel_ratio`が、1回の実行を指す名前は`run_name`が、
//! 世界を読ませて報告だけを採る操作サービスは`world_report_environment`が、
//! 世界を読まずに報告だけを採る操作サービスは`report_only_environment`が、
//! 絵を読む操作サービスは`run_environment`が持つ。

#[path = "acceptance/アプリの起こし方def.rs"]
mod アプリの起こし方def;
#[path = "acceptance/アプリの起動def.rs"]
mod アプリの起動def;
#[path = "acceptance/描き終わりの決め方def.rs"]
mod 描き終わりの決め方def;
#[path = "acceptance/書き出しの形式def.rs"]
mod 書き出しの形式def;
mod error;
#[path = "acceptance/終了時報告def.rs"]
mod 終了時報告def;
#[path = "acceptance/描画フレーム数def.rs"]
mod 描画フレーム数def;
#[path = "acceptance/判定の名前def.rs"]
mod 判定の名前def;
#[path = "acceptance/判定が比べる値def.rs"]
mod 判定が比べる値def;
#[path = "acceptance/完成した起動引数def.rs"]
mod 完成した起動引数def;
#[path = "acceptance/アプリの起動指定def.rs"]
mod アプリの起動指定def;
#[path = "acceptance/画素の幾何.rs"]
mod 画素の幾何;
#[path = "acceptance/画素の占める割合def.rs"]
mod 画素の占める割合def;
#[path = "acceptance/読み戻しの置き場def.rs"]
mod 読み戻しの置き場def;
#[path = "acceptance/圧縮前のhdr画像def.rs"]
mod 圧縮前のhdr画像def;
#[path = "acceptance/読み戻し画像def.rs"]
mod 読み戻し画像def;
#[path = "acceptance/読み戻しの寸法.rs"]
mod 読み戻しの寸法;
#[path = "acceptance/報告の行def.rs"]
mod 報告の行def;
#[path = "acceptance/世界を読まずに報告を採る実行環境def.rs"]
mod 世界を読まずに報告を採る実行環境def;
#[path = "acceptance/報告の区画def.rs"]
mod 報告の区画def;
#[path = "acceptance/予約済みの選択肢.rs"]
mod 予約済みの選択肢;
#[path = "acceptance/描画検収の実行環境def.rs"]
mod 描画検収の実行環境def;
#[path = "acceptance/検収の実行名def.rs"]
mod 検収の実行名def;
#[path = "acceptance/実行時アセットルートdef.rs"]
mod 実行時アセットルートdef;
#[path = "acceptance/検収シーン名def.rs"]
mod 検収シーン名def;
#[cfg(test)]
#[path = "acceptance/出力の置き場test準備.rs"]
mod 出力の置き場test準備;
#[path = "acceptance/世界を読ませて報告を採る実行環境def.rs"]
mod 世界を読ませて報告を採る実行環境def;

pub use アプリの起こし方def::アプリの起こし方;
pub use 書き出しの形式def::書き出しの形式;
pub use error::{判定Error, 判定ErrorKind, 検収Error};
pub use 終了時報告def::終了時報告;
pub use 描画フレーム数def::描画フレーム数;
pub use 判定の名前def::判定の名前;
pub use 判定が比べる値def::判定が比べる値;
pub use アプリの起動指定def::アプリの起動指定;
pub use 画素の幾何::{画像の幅, 画像の高さ, 画素の横位置, 画素の番号, 画素の縦位置};
pub use 画素の占める割合def::画素の占める割合;
pub use 圧縮前のhdr画像def::圧縮前のHDR画像;
pub use 読み戻し画像def::読み戻し画像;
pub use 報告の行def::報告の行;
pub use 世界を読まずに報告を採る実行環境def::世界を読まずに報告を採る実行環境;
pub use 報告の区画def::報告の区画;
pub use 描画検収の実行環境def::{描画検収の実行環境, 検収の1回の実行};
pub use 検収の実行名def::検収の実行名;
pub use 実行時アセットルートdef::実行時アセットルート;
pub use 検収シーン名def::検収シーン名;
pub use 世界を読ませて報告を採る実行環境def::世界を読ませて報告を採る実行環境;
