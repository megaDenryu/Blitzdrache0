//! @rejected 見下ろし図の下書きは書き出さない。
//! @purpose 材料のソースルートとチャンクのソースのパスの型は、呼び手が `blitz_asset_compiler` を直接知らずに作れるよう、コンパイラの同名の型をそのまま再公開する。
//! @purpose このクレートはエディターの層(`blitz_editor*`)と描画を知らない。再生のほかに、利用者が選ぶ「書き出す」の操作からも同じ変換を使うためである。
//! @see `_doc/設計/試遊の編集した世界の再生の実装の設計.md`

#![forbid(unsafe_code)]

#[cfg(test)]
#[path = "テストツール.rs"]
mod テストツール;

#[path = "into異常停止のメッセージ.rs"]
mod into異常停止のメッセージ;
#[path = "エディターのチャンク座標からエンジンのチャンク座標を作る.rs"]
mod エディターのチャンク座標からエンジンのチャンク座標を作る;
#[path = "エンジン材質名による層割当.rs"]
mod エンジン材質名による層割当;
#[path = "シーンのファイルの書き出しerror.rs"]
mod シーンのファイルの書き出しerror;
#[path = "シーンのファイルの書き出しコマンドdef.rs"]
mod シーンのファイルの書き出しコマンドdef;
#[path = "チャンクの中身のベイク結果def.rs"]
mod チャンクの中身のベイク結果def;
#[path = "チャンクの中身の知らせdef.rs"]
mod チャンクの中身の知らせdef;
#[path = "チャンクの変換error.rs"]
mod チャンクの変換error;
#[path = "チャンクの変換元def.rs"]
mod チャンクの変換元def;
#[path = "プレハブのベイク結果def.rs"]
mod プレハブのベイク結果def;
#[path = "プロジェクトの参照先def.rs"]
mod プロジェクトの参照先def;
#[path = "プロジェクトのプレハブを組む.rs"]
mod プロジェクトのプレハブを組む;
#[path = "ベイクの知らせdef.rs"]
mod ベイクの知らせdef;
#[path = "ベイクの知らせlist.rs"]
mod ベイクの知らせlist;
#[path = "ベイクした声の控えdef.rs"]
mod ベイクした声の控えdef;
#[path = "ベイクした声の数def.rs"]
mod ベイクした声の数def;
#[path = "人物の変換error.rs"]
mod 人物の変換error;
#[path = "人物の変換元def.rs"]
mod 人物の変換元def;
#[path = "人物の変換結果def.rs"]
mod 人物の変換結果def;
#[path = "区画割りからエンジンのチャンク一辺を作る.rs"]
mod 区画割りからエンジンのチャンク一辺を作る;
#[path = "台本の変換元def.rs"]
mod 台本の変換元def;
#[path = "変換したチャンクdef.rs"]
mod 変換したチャンクdef;
#[path = "実行時のチャンク内座標def.rs"]
mod 実行時のチャンク内座標def;
#[path = "実行時のチャンク内座標の生成error.rs"]
mod 実行時のチャンク内座標の生成error;
#[path = "書き出した世界def.rs"]
mod 書き出した世界def;
#[path = "書き出しの所要時間観測結果def.rs"]
mod 書き出しの所要時間観測結果def;
#[path = "組んだチャンクの中身def.rs"]
mod 組んだチャンクの中身def;
#[path = "組んだプレハブdef.rs"]
mod 組んだプレハブdef;
#[path = "組めなかったチャンクの中身def.rs"]
mod 組めなかったチャンクの中身def;
#[path = "置けなかった人物def.rs"]
mod 置けなかった人物def;
#[path = "置けなかった人物list.rs"]
mod 置けなかった人物list;

pub use blitz_asset_compiler::{ソースルート, 世界のソースのパス};
pub use シーンのファイルの書き出しerror::シーンのファイルの書き出しError;
pub use シーンのファイルの書き出しコマンドdef::シーンのファイルの書き出しCommand;
pub use チャンクの中身のベイク結果def::チャンクの中身のベイク結果;
pub use チャンクの中身の知らせdef::チャンクの中身の知らせ;
pub use チャンクの変換error::チャンクの変換Error;
pub use プレハブのベイク結果def::{プレハブのベイクの知らせ, プレハブのベイク結果, 読めなかったか断られたプレハブ};
pub use ベイクした声の数def::ベイクした声の数;
pub use ベイクの知らせdef::ベイクの知らせ;
pub use 人物の変換error::人物の変換Error;
pub(crate) use 実行時のチャンク内座標の生成error::実行時のチャンク内座標の生成Error;
pub use 書き出した世界def::書き出した世界;
pub use 書き出しの所要時間観測結果def::書き出しの所要時間観測結果;
pub use 組めなかったチャンクの中身def::組めなかったチャンクの中身;
pub use 置けなかった人物def::置けなかった人物;
pub use 置けなかった人物list::置けなかった人物List;
