//! エディター基盤のコア(ネイティブ版エディターの層3)。エディター基盤のコアとは、編集ファイルを開いて閉じて保存し、操作コマンドを適用・取り消し・やり直しして、
//! その履歴と保存済みかどうかを持つ層のことである。
//!
//! この層は画面も、ゲームドメインも、道具の資源の形も知らない。道具のコア(層5)は自分の編集ファイルの型へ `編集できるファイル` と `保存できるファイル` を実装し、
//! コマンド・確かめた適用・取り消しの材料・変更の範囲の型を自分で決める。取り消しは、コマンドが適用のときに返した取り消しの材料で戻し、
//! やり直しは同じコマンドを確かめてから適用し直す(2026-10-05 オーナー裁定)。
//!
//! 使い方: 開いている編集ファイルを入れる入れ物(ネイティブのファイルの開閉と、Web の道具の開いている編集ファイルの集まり)が `開いている編集ファイルの識別子の発行元` を1つずつ持ち、道具のコアのファイルを `開いている編集ファイル::新しいファイルを開く` か `開いている編集ファイル::try_保存先から開く` で
//! その発行元を渡して開き、`try_applyコマンド`・`取り消す`・`やり直す`・`try_保存する` を呼ぶ。開いている編集ファイルは開くたびに新しい識別子を持つ。
//! 適用・取り消し・やり直しは、道具の語彙の変更の範囲を返す。画面はその範囲だけを描き直す。適用・取り消し・やり直しが内容を変えるたびに、開いている編集ファイルは `編集ファイルの版` を1つ進める。
//!
//! 注意: このクレートは ash・blitz_render・egui・egui-winit・winit・sengen_egui に、推移的にも依存しない。
//! 直接の依存の向きは `xtask/src/conform/依存の白リスト/ledger.rs` の白リストが機械で強制する。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「判断17」。

#![forbid(unsafe_code)]
#![warn(missing_docs)]

#[cfg(test)]
#[path = "テストツール.rs"]
mod テストツール;

#[path = "インスペクターの欄def.rs"]
mod インスペクターの欄def;
#[path = "エディターの利用者ごとの設定のパスの宣言.rs"]
mod エディターの利用者ごとの設定のパスの宣言;
#[path = "コマンドの列をファイルへ適用する工程.rs"]
mod コマンドの列をファイルへ適用する工程;
#[path = "ファイルと操作の履歴def.rs"]
mod ファイルと操作の履歴def;
#[path = "ファイルの拡張子def.rs"]
mod ファイルの拡張子def;
#[path = "ファイル置き場def.rs"]
mod ファイル置き場def;
#[path = "保存した時点def.rs"]
mod 保存した時点def;
#[path = "保存できるファイルdef.rs"]
mod 保存できるファイルdef;
#[path = "保存の内容def.rs"]
mod 保存の内容def;
#[path = "保存先def.rs"]
mod 保存先def;
#[path = "保存先と保存した時点def.rs"]
mod 保存先と保存した時点def;
#[path = "入出力の向きdef.rs"]
mod 入出力の向きdef;
#[path = "再生中の世界の見せ方def.rs"]
mod 再生中の世界の見せ方def;
#[path = "再生中の世界への書き込みdef.rs"]
mod 再生中の世界への書き込みdef;
#[path = "再生中の欄の名前def.rs"]
mod 再生中の欄の名前def;
#[path = "再生中の欄の識別子def.rs"]
mod 再生中の欄の識別子def;
#[path = "再生中の物def.rs"]
mod 再生中の物def;
#[path = "再生中の物の名前def.rs"]
mod 再生中の物の名前def;
#[path = "履歴の上限の件数def.rs"]
mod 履歴の上限の件数def;
#[path = "履歴の位置def.rs"]
mod 履歴の位置def;
#[path = "履歴の通し番号def.rs"]
mod 履歴の通し番号def;
#[path = "履歴の項目def.rs"]
mod 履歴の項目def;
#[path = "戻した結果def.rs"]
mod 戻した結果def;
#[path = "指摘の内容def.rs"]
mod 指摘の内容def;
#[path = "操作の履歴def.rs"]
mod 操作の履歴def;
#[path = "是正方法def.rs"]
mod 是正方法def;
#[path = "検査した件数def.rs"]
mod 検査した件数def;
#[path = "検査できるファイルdef.rs"]
mod 検査できるファイルdef;
#[path = "検査の指摘def.rs"]
mod 検査の指摘def;
#[path = "検査の結果def.rs"]
mod 検査の結果def;
#[path = "欄の値def.rs"]
mod 欄の値def;
#[path = "欄の変更def.rs"]
mod 欄の変更def;
#[path = "欄の数値def.rs"]
mod 欄の数値def;
#[path = "欄の書き換えの可否def.rs"]
mod 欄の書き換えの可否def;
#[path = "欄の番号def.rs"]
mod 欄の番号def;
#[path = "欄の見出しdef.rs"]
mod 欄の見出しdef;
#[path = "欄の選択肢def.rs"]
mod 欄の選択肢def;
#[path = "編集できるファイルdef.rs"]
mod 編集できるファイルdef;
#[path = "編集ファイルの版def.rs"]
mod 編集ファイルの版def;
#[path = "適用したコマンドの列def.rs"]
mod 適用したコマンドの列def;
#[path = "適用した結果def.rs"]
mod 適用した結果def;
#[path = "重大度def.rs"]
mod 重大度def;
#[path = "開いている編集ファイルdef.rs"]
mod 開いている編集ファイルdef;
#[path = "開いている編集ファイルの識別子def.rs"]
mod 開いている編集ファイルの識別子def;
#[path = "開いている編集ファイルの識別子の発行元def.rs"]
mod 開いている編集ファイルの識別子の発行元def;
#[path = "開けない理由def.rs"]
mod 開けない理由def;

pub use インスペクターの欄def::インスペクターの欄;
pub use エディターの利用者ごとの設定のパスの宣言::{エディターの利用者ごとの設定のパス, エディターの設定のディレクトリのパス};
pub use ファイルの拡張子def::ファイルの拡張子;
pub use 保存した時点def::保存した時点;
pub use 保存できるファイルdef::保存できるファイル;
pub use 保存の内容def::保存の内容;
pub use 保存先def::{保存先, 保存先の入出力Error};
pub use 入出力の向きdef::入出力の向き;
pub use 再生中の世界の見せ方def::再生中の世界の見せ方;
pub use 再生中の世界への書き込みdef::再生中の世界への書き込み;
pub use 再生中の欄の名前def::再生中の欄の名前;
pub use 再生中の欄の識別子def::再生中の欄の識別子;
pub use 再生中の物def::再生中の物;
pub use 再生中の物の名前def::再生中の物の名前;
pub use 履歴の上限の件数def::{履歴の上限の件数, 履歴の上限の件数の生成Error};
pub use 履歴の位置def::履歴の位置;
pub use 履歴の通し番号def::履歴の通し番号;
pub use 戻した結果def::戻した結果;
pub use 指摘の内容def::{指摘の内容, 指摘の内容の生成Error};
pub use 是正方法def::{是正方法, 是正方法の生成Error};
pub use 検査した件数def::検査した件数;
pub use 検査できるファイルdef::検査できるファイル;
pub use 検査の指摘def::検査の指摘;
pub use 検査の結果def::検査の観測結果;
pub use 欄の値def::欄の値;
pub use 欄の変更def::欄の変更;
pub use 欄の数値def::{欄の数値, 欄の数値の置き換えError};
pub use 欄の書き換えの可否def::欄の書き換えの可否;
pub use 欄の番号def::欄の番号;
pub use 欄の見出しdef::欄の見出し;
pub use 欄の選択肢def::欄の選択肢;
pub use 編集できるファイルdef::編集できるファイル;
pub use 編集ファイルの版def::編集ファイルの版;
pub use 適用した結果def::適用した結果;
pub use 重大度def::重大度;
pub use 開いている編集ファイルdef::開いている編集ファイル;
pub use 開いている編集ファイルの識別子def::開いている編集ファイルの識別子;
pub use 開いている編集ファイルの識別子の発行元def::開いている編集ファイルの識別子の発行元;
pub use 開けない理由def::編集ファイルを開くError;

/// パスの基盤の型と宣言のマクロ。保存先が絶対ファイルパスを持つため、層3より上の層(道具のコアと画面とエディターの実行ファイル)はこの再公開からパスの基盤を使う。
pub use blitz_file::{ディレクトリ名, パスの木, ルートの生成Error, 名前の生成Error, 拡張子, 相対ディレクトリパス, 絶対ディレクトリパス, 絶対ファイルパス};
