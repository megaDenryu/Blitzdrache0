//! @explain @purpose @contract @see 人物定義の道具のコア(ネイティブ版エディターの層5のうち、画面を持たない側)。
//!
//! 人物定義とは、1人の人物が誰かを表す定義であり、見出し(識別子と名前と作者)・プロフィール(設定・口調・動機・劇薬の種)・つながり・RPG の会話の4つの区切りを持つ。位置と見た目は持たない。
//! 1人1ファイルで、拡張子は `blitzperson`、中身は JSON である。人物定義のファイルが層3の `保存できるファイル` を実装する。
//! 保存の形は、リリースバージョンと開発バージョンの組を、枠と定義した区切りごとに持つ。定義していない区切り(見た目など)は、知らない区切りとして書かれた文字のまま持ち、保存で元の位置へ書き戻す。フォルダーを読む処理は、知らない区切りの名前を `読んだ人物定義` に残す。
//! 人物のフォルダーを読む処理は、プロジェクトフォルダーの `人物/` の下の人物定義を全部読み、識別子の重なりと、暫定の配置ファイル `人物/人物の配置.json` が指す人物の存在を確認する。さらに、プロジェクトフォルダーの進行の定義のファイルも読み、場面の条件の章と時間帯の名前を進行の定義の番号へ変換して、名前の誤りと逆向きの章の範囲を問題に並べる。変換した進行の条件は読んだ人物のフォルダーが持ち、場面の判定は `blitz_rpg_conversation` の判定の関数が行う。進行に照らした人物は、章と時間帯の全部の組ごとの判定(時点ごとの判定)と、書き手が気づかずに書いた疑いのある所(場面の警告)を返す。この処理は、最初の1件で止めずに、見つかった問題をすべてまとめて返す。
//! 声のフォルダーの目録を作る処理は、プロジェクトフォルダーの `声/` の直下の拡張子 `wav` のファイルから、ファイルごとの大きさと最終更新時刻だけを並べた目録(中身は読まない)を作る。声のフォルダーを読む処理は、目録の全部のファイルの名前が台詞の識別子(16桁の小文字の16進数)であることを確認し、前回の読み込みで全部を検査できた目録(読み込み基準)と大きさと最終更新時刻が違うファイルだけ中身を読んで WAV であることを確認して、台詞の識別子から声のファイルを参照できる値にする。名前の誤りや読めないファイルがあっても、人物のフォルダーと同じく最初の1件で止めず、見つかった問題をすべてまとめて返す。`声/` が無ければ声が0件の結果になる。
//! 配置で指定したチャンクが世界にあるかと、位置がそのチャンクの中にあるかは、シーンのファイルを読む書き出し処理で確認する。
//!
//! 注意: このクレートはエンジンも描画もゲームも実行時の形もシーンのファイルも知らない。直接の依存の向きは、`xtask/src/conform/依存の白リスト/ledger.rs` の白リストを使った検査で機械的に制限している。
//! 参照: `_doc/設計/人物定義の形式とベイクの実装の設計.md` の判断A0〜A5・B1〜B4・C1・D1・E1、`_doc/設計/声の再生の最小の通しの実装の設計.md` の判断3。

#![forbid(unsafe_code)]

#[cfg(test)]
#[path = "テストツール.rs"]
mod テストツール;

#[path = "つながりの相手def.rs"]
mod つながりの相手def;
#[path = "ファイルごとの読み飛ばした区切りdef.rs"]
mod ファイルごとの読み飛ばした区切りdef;
#[path = "人物1人を進行に照らした結果def.rs"]
mod 人物1人を進行に照らした結果def;
#[path = "人物のrpgの会話def.rs"]
mod 人物のrpgの会話def;
#[path = "人物のつながりdef.rs"]
mod 人物のつながりdef;
#[path = "人物のフォルダーdef.rs"]
mod 人物のフォルダーdef;
#[path = "人物のフォルダーのread_error.rs"]
mod 人物のフォルダーのread_error;
#[path = "人物のフォルダーのパスの宣言.rs"]
mod 人物のフォルダーのパスの宣言;
#[path = "人物のフォルダーの中身を並べた結果def.rs"]
mod 人物のフォルダーの中身を並べた結果def;
#[path = "人物のフォルダーの問題def.rs"]
mod 人物のフォルダーの問題def;
#[path = "人物のプロフィールdef.rs"]
mod 人物のプロフィールdef;
#[path = "人物の名前def.rs"]
mod 人物の名前def;
#[path = "人物の見出しdef.rs"]
mod 人物の見出しdef;
#[path = "人物の識別子def.rs"]
mod 人物の識別子def;
#[path = "人物の識別子の生成error.rs"]
mod 人物の識別子の生成error;
#[path = "人物の配置def.rs"]
mod 人物の配置def;
#[path = "人物の配置ファイルdef.rs"]
mod 人物の配置ファイルdef;
#[path = "人物定義def.rs"]
mod 人物定義def;
#[path = "人物定義のコマンドdef.rs"]
mod 人物定義のコマンドdef;
#[path = "人物定義のコマンドの確認error.rs"]
mod 人物定義のコマンドの確認error;
#[path = "人物定義のファイルdef.rs"]
mod 人物定義のファイルdef;
#[path = "人物定義の書き換えdef.rs"]
mod 人物定義の書き換えdef;
#[path = "人物定義の編集def.rs"]
mod 人物定義の編集def;
#[path = "会話def.rs"]
mod 会話def;
#[path = "会話の場面def.rs"]
mod 会話の場面def;
#[path = "会話の行def.rs"]
mod 会話の行def;
#[path = "保存の形def.rs"]
mod 保存の形def;
#[path = "動機def.rs"]
mod 動機def;
#[path = "動機の生成error.rs"]
mod 動機の生成error;
#[path = "参照先の読み手def.rs"]
mod 参照先の読み手def;
#[path = "台詞の識別子の畳み込みdef.rs"]
mod 台詞の識別子の畳み込みdef;
#[path = "場所の名前def.rs"]
mod 場所の名前def;
#[path = "場面の声の有無def.rs"]
mod 場面の声の有無def;
#[path = "場面の条件def.rs"]
mod 場面の条件def;
#[path = "場面の条件の誤りdef.rs"]
mod 場面の条件の誤りdef;
#[path = "場面の表示の材料def.rs"]
mod 場面の表示の材料def;
#[path = "場面の警告def.rs"]
mod 場面の警告def;
#[path = "声のフォルダーdef.rs"]
mod 声のフォルダーdef;
#[path = "声のフォルダーのread_error.rs"]
mod 声のフォルダーのread_error;
#[path = "声のフォルダーのパスの宣言.rs"]
mod 声のフォルダーのパスの宣言;
#[path = "声のフォルダーの問題def.rs"]
mod 声のフォルダーの問題def;
#[path = "声のフォルダーの目録def.rs"]
mod 声のフォルダーの目録def;
#[path = "声のフォルダーの目録を読む.rs"]
mod 声のフォルダーの目録を読む;
#[path = "声の読み込み基準def.rs"]
mod 声の読み込み基準def;
#[path = "変える手def.rs"]
mod 変える手def;
#[path = "変える手kind.rs"]
mod 変える手kind;
#[path = "改行を含まない文字列def.rs"]
mod 改行を含まない文字列def;
#[path = "文字列の生成error.rs"]
mod 文字列の生成error;
#[path = "時点ごとの判定def.rs"]
mod 時点ごとの判定def;
#[path = "空でないlist.rs"]
mod 空でないlist;
#[path = "空でない文字列def.rs"]
mod 空でない文字列def;
#[path = "章の範囲def.rs"]
mod 章の範囲def;
#[path = "置く人物def.rs"]
mod 置く人物def;
#[path = "読み込み中の人物のフォルダーdef.rs"]
mod 読み込み中の人物のフォルダーdef;
#[path = "読み込み中の声のフォルダーdef.rs"]
mod 読み込み中の声のフォルダーdef;
#[path = "読んだ人物のファイルdef.rs"]
mod 読んだ人物のファイルdef;
#[path = "読んだ人物のフォルダーdef.rs"]
mod 読んだ人物のフォルダーdef;
#[path = "読んだ声のファイルdef.rs"]
mod 読んだ声のファイルdef;
#[path = "読んだ声のフォルダーdef.rs"]
mod 読んだ声のフォルダーdef;
#[path = "進行に照らした人物def.rs"]
mod 進行に照らした人物def;
#[path = "進行に照らした場面def.rs"]
mod 進行に照らした場面def;
#[path = "進行の条件を持つ人物定義def.rs"]
mod 進行の条件を持つ人物定義def;
#[path = "選ばれた場面の集計def.rs"]
mod 選ばれた場面の集計def;
#[path = "配置ファイルの保存の形def.rs"]
mod 配置ファイルの保存の形def;

pub use つながりの相手def::つながりの相手;
pub use ファイルごとの読み飛ばした区切りdef::ファイルごとの読み飛ばした区切り;
pub use 人物1人を進行に照らした結果def::{人物1人を進行に照らした結果, 場面ごとの条件の誤り, 時点ごとの場面の番号};
pub use 人物のrpgの会話def::人物のRPGの会話;
pub use 人物のつながりdef::人物のつながり;
pub use 人物のフォルダーdef::人物のフォルダー;
pub use 人物のフォルダーのread_error::人物のフォルダーのreadError;
pub use 人物のフォルダーの問題def::人物のフォルダーの問題;
pub use 人物のプロフィールdef::人物のプロフィール;
pub use 人物の名前def::人物の名前;
pub use 人物の見出しdef::人物の見出し;
pub use 人物の識別子def::人物の識別子;
pub use 人物の識別子の生成error::人物の識別子の生成Error;
pub use 人物の配置def::人物の配置;
pub use 人物の配置ファイルdef::人物の配置ファイル;
pub use 人物定義def::人物定義;
pub use 人物定義のコマンドdef::{
    つながりCommand, つながりの相手の番号, プロフィールCommand, 人物定義Command, 会話の種類Kind, 会話の行Command, 会話の行の番号, 動機Command, 場面Command, 場面の番号, 見出しCommand
};
pub use 人物定義のコマンドの確認error::人物定義のコマンドの確認Error;
pub use 人物定義のファイルdef::人物定義のファイル;
pub use 人物定義の書き換えdef::人物定義の書き換え;
pub use 会話def::会話;
pub use 会話の場面def::会話の場面;
pub use 会話の行def::会話の行;
pub use 保存の形def::{人物定義のreadError, 定義した区切り, 知らない区切り, 読んだ人物定義};
pub use 動機def::動機;
pub use 動機の生成error::動機の生成Error;
pub use 参照先の読み手def::{一覧に載せた人物, 人物の一覧, 参照先の読み手, 読んだ参照先, 読んだ進行の定義, 読んだ配置, 進行の定義の読み込みの状態, 配置への載り方Kind};
pub use 場所の名前def::場所の名前;
pub use 場面の声の有無def::{場面の声の有無, 声つきの会話の行, 声の有無Kind};
pub use 場面の条件def::場面の条件;
pub use 場面の条件の誤りdef::場面の条件の誤り;
pub use 場面の表示の材料def::場面の表示の材料;
pub use 場面の警告def::場面の警告;
pub use 声のフォルダーdef::声のフォルダー;
pub use 声のフォルダーのread_error::声のフォルダーのreadError;
pub use 声のフォルダーの問題def::声のフォルダーの問題;
pub use 声のフォルダーの目録def::声のフォルダーの目録;
pub use 声の読み込み基準def::声の読み込み基準;
pub use 変える手def::変える手;
pub use 変える手kind::変える手Kind;
pub use 改行を含まない文字列def::改行を含まない文字列;
pub use 文字列の生成error::文字列の生成Error;
pub use 時点ごとの判定def::時点ごとの判定;
pub use 空でないlist::空でないList;
pub use 空でない文字列def::空でない文字列;
pub use 章の範囲def::章の範囲;
pub use 置く人物def::置く人物;
pub use 読んだ人物のフォルダーdef::読んだ人物のフォルダー;
pub use 読んだ声のファイルdef::読んだ声のファイル;
pub use 読んだ声のフォルダーdef::読んだ声のフォルダー;
pub use 進行に照らした人物def::進行に照らした人物;
pub use 進行に照らした場面def::進行に照らした場面;
pub use 配置ファイルの保存の形def::人物の配置ファイルのreadError;

use 人物のフォルダーのパスの宣言::人物定義のパス;
use 人物のフォルダーの中身を並べた結果def::人物のフォルダーの中身を並べた結果;
use 台詞の識別子の畳み込みdef::台詞の識別子の畳み込み;
use 声のフォルダーのパスの宣言::声のパス;
use 読み込み中の人物のフォルダーdef::読み込み中の人物のフォルダー;
use 読み込み中の声のフォルダーdef::読み込み中の声のフォルダー;
use 読んだ人物のファイルdef::読んだ人物のファイル;
use 進行の条件を持つ人物定義def::進行の条件を持つ人物定義;
use 選ばれた場面の集計def::選ばれた場面の集計;
