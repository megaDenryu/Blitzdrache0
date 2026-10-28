//! Web の契約(クレート名は仮の名前)。Web の契約とは、ブラウザの操作を層3の開いている編集ファイルへ届けるための、HTTP と非同期の実行時を知らない部分のことである。
//!
//! 持つものは、道具の通信の変換の trait・道具の通信の変換の登録簿・Web の道具の開いている編集ファイルの集まり・起動の印・基準・Web の要求と返事と変更の通知・要求の受け手・プロジェクト置き場からの相対パスである。
//! 道具(層5の道具の通信の変換)は `道具の通信の変換` を実装し、コンポジションルート(層6)が登録簿へ登録する。Web ゲートウェイは JSON を Web の要求へ読み、要求の受け手の返事と失敗を HTTP へ写すだけである。
//! 要求の受け手はイベントループの1か所で動き、基準の照合と適用を1回の処理の中で行う。照合と適用の間に版が進まないようにするためである。
//! 異常終了からの復旧のために、保存していない変更があるあいだ、保存先の隣へ自動保存のファイル(拡張子 `blitzautosave`)を書く。自動保存のファイルの場所の決め方・書く・消す・探す・戻すは、型を消した編集ファイルと集まりと要求の受け手(`自動保存の復旧`)が持つ。保存の形の中身は道具のコアが作り、このクレートは道具を知らないまま書く。
//!
//! 機能 `typescript` のときだけ、ブラウザが送るか受ける型の TypeScript の本文を組み立て、実行ファイル `web_core_typescript` がそれを標準出力へ出す。
//!
//! 注意: このクレートは axum・tokio・HTTP を知らない。依存の向きは `xtask/src/conform/依存の白リスト/ledger.rs` の白リストが機械で強制する。
//! 参照: `_doc/設計/エディターのWeb配信基盤.md`「層と依存の向き」「判断1」「判断2」、`_doc/設計/エディターのWeb配信基盤の第1段の実装の設計.md`「単位の境目の契約」。

#![forbid(unsafe_code)]
#![warn(missing_docs)]

#[path = "名前を付けて保存する要求def.rs"]
mod 名前を付けて保存する要求def;
#[path = "未保存の変更の扱いdef.rs"]
mod 未保存の変更の扱いdef;
#[path = "編集ファイルの並びdef.rs"]
mod 編集ファイルの並びdef;
#[path = "編集ファイルの保存先の通知def.rs"]
mod 編集ファイルの保存先の通知def;
#[path = "編集ファイルの開閉.rs"]
mod 編集ファイルの開閉;
#[path = "編集ファイルを閉じた通知def.rs"]
mod 編集ファイルを閉じた通知def;
#[path = "閉じる要求def.rs"]
mod 閉じる要求def;
pub use 名前を付けて保存する要求def::名前を付けて保存する要求;
pub use 未保存の変更の扱いdef::未保存の変更の扱い;
pub use 編集ファイルの保存先の通知def::編集ファイルの保存先の通知;
pub use 編集ファイルを閉じた通知def::編集ファイルを閉じた通知;
pub use 閉じる要求def::閉じる要求;

#[path = "保存先と自動保存の更新順def.rs"]
mod 保存先と自動保存の更新順def;
#[path = "自動保存の失敗の通知状態def.rs"]
mod 自動保存の失敗の通知状態def;

#[path = "自動保存と保存先def.rs"]
mod 自動保存と保存先def;
#[path = "自動保存の持ち主def.rs"]
mod 自動保存の持ち主def;

#[cfg(test)]
#[path = "テストツール.rs"]
mod テストツール;

#[cfg(feature = "typescript")]
#[path = "typescriptの本文def.rs"]
mod typescriptの本文def;
#[path = "webの要求def.rs"]
mod webの要求def;
#[path = "webの返事def.rs"]
mod webの返事def;
#[path = "webの道具の開いている編集ファイルの集まりdef.rs"]
mod webの道具の開いている編集ファイルの集まりdef;
#[path = "コマンドの送信の要求def.rs"]
mod コマンドの送信の要求def;
#[path = "プロジェクト置き場def.rs"]
mod プロジェクト置き場def;
#[path = "プロジェクト置き場の書き換えerrordef.rs"]
mod プロジェクト置き場の書き換えerrordef;
#[path = "保存先の一覧の返事def.rs"]
mod 保存先の一覧の返事def;
#[path = "保存先の検索結果def.rs"]
mod 保存先の検索結果def;
#[path = "取り消しとやり直しの返事def.rs"]
mod 取り消しとやり直しの返事def;
#[path = "型を消した編集ファイルdef.rs"]
mod 型を消した編集ファイルdef;
#[path = "型を消した道具def.rs"]
mod 型を消した道具def;
#[path = "基準def.rs"]
mod 基準def;
#[path = "基準と保存の状態def.rs"]
mod 基準と保存の状態def;
#[path = "変更の通知def.rs"]
mod 変更の通知def;
#[path = "実体の表記def.rs"]
mod 実体の表記def;
#[path = "拡張子の表記def.rs"]
mod 拡張子の表記def;
#[path = "未保存の編集ファイルの保存の結果def.rs"]
mod 未保存の編集ファイルの保存の結果def;
#[path = "登録簿とプロジェクト置き場def.rs"]
mod 登録簿とプロジェクト置き場def;
#[path = "編集ファイルの一覧の返事def.rs"]
mod 編集ファイルの一覧の返事def;
#[path = "編集ファイルの取得の返事def.rs"]
mod 編集ファイルの取得の返事def;
#[path = "編集ファイルの版の番号def.rs"]
mod 編集ファイルの版の番号def;
#[path = "編集ファイルを開く係def.rs"]
mod 編集ファイルを開く係def;
#[path = "置き場からの相対パスdef.rs"]
mod 置き場からの相対パスdef;
#[path = "置き場からの相対パスの表記def.rs"]
mod 置き場からの相対パスの表記def;
#[path = "置き場の下の保存先def.rs"]
mod 置き場の下の保存先def;
#[path = "置き場の実体def.rs"]
mod 置き場の実体def;
#[path = "自動保存のファイルdef.rs"]
mod 自動保存のファイルdef;
#[path = "自動保存の使い方def.rs"]
mod 自動保存の使い方def;
#[path = "自動保存の候補def.rs"]
mod 自動保存の候補def;
#[path = "自動保存の候補listdef.rs"]
mod 自動保存の候補listdef;
#[path = "自動保存の失敗def.rs"]
mod 自動保存の失敗def;
#[path = "自動保存の復旧def.rs"]
mod 自動保存の復旧def;
#[path = "自動保存の操作def.rs"]
mod 自動保存の操作def;
#[path = "要求の処理errordef.rs"]
mod 要求の処理errordef;
#[path = "要求の受け手def.rs"]
mod 要求の受け手def;
#[path = "要求を受けた結果def.rs"]
mod 要求を受けた結果def;
#[path = "起動の印def.rs"]
mod 起動の印def;
#[path = "道具と保存先の指定def.rs"]
mod 道具と保存先の指定def;
#[path = "道具の種類の名前def.rs"]
mod 道具の種類の名前def;
#[path = "道具の種類の名前の生成errordef.rs"]
mod 道具の種類の名前の生成errordef;
#[path = "道具の編集ファイルdef.rs"]
mod 道具の編集ファイルdef;
#[path = "道具の通信の変換def.rs"]
mod 道具の通信の変換def;
#[path = "道具の通信の変換の登録簿def.rs"]
mod 道具の通信の変換の登録簿def;
#[path = "開いている編集ファイルの識別子の番号def.rs"]
mod 開いている編集ファイルの識別子の番号def;

#[cfg(feature = "typescript")]
pub use typescriptの本文def::TypeScriptの本文;
pub use webの要求def::Webの要求;
pub use webの返事def::Webの返事;
pub use webの道具の開いている編集ファイルの集まりdef::Webの道具の開いている編集ファイルの集まり;
pub use コマンドの送信の要求def::コマンドの送信の要求;
pub use プロジェクト置き場def::{プロジェクト置き場, 置き場からの相対パスの変換Error};
pub use プロジェクト置き場の書き換えerrordef::プロジェクト置き場の書き換えError;
pub use 保存先の一覧の返事def::{保存先の一覧の返事, 道具の保存先List};
pub use 取り消しとやり直しの返事def::取り消しとやり直しの返事;
pub use 基準def::基準;
pub use 基準と保存の状態def::基準と保存の状態;
pub use 変更の通知def::{変更の通知, 編集ファイルの変更の通知};
pub use 拡張子の表記def::拡張子の表記;
pub use 未保存の編集ファイルの保存の結果def::未保存の編集ファイルの保存の結果;
pub use 編集ファイルの一覧の返事def::{編集ファイルの一覧の返事, 編集ファイルの一覧の項目};
pub use 編集ファイルの取得の返事def::編集ファイルの取得の返事;
pub use 編集ファイルの版の番号def::編集ファイルの版の番号;
pub use 置き場からの相対パスdef::{置き場からの相対パス, 置き場からの相対パスの生成Error};
pub use 置き場からの相対パスの表記def::置き場からの相対パスの表記;
pub use 置き場の下の保存先def::置き場の下の保存先;
pub use 自動保存の使い方def::自動保存の使い方;
pub use 自動保存の候補listdef::自動保存の候補List;
pub use 自動保存の失敗def::自動保存の失敗;
pub use 自動保存の復旧def::自動保存の復旧;
pub use 要求の処理errordef::要求の処理Error;
#[path = "要求の処理errorkinddef.rs"]
mod 要求の処理errorkinddef;
pub use 要求の処理errorkinddef::要求の処理ErrorKind;
pub use 要求の受け手def::要求の受け手;
pub use 要求を受けた結果def::要求を受けた結果;
pub use 起動の印def::起動の印;
pub use 道具と保存先の指定def::道具と保存先の指定;
pub use 道具の種類の名前def::道具の種類の名前;
pub use 道具の種類の名前の生成errordef::道具の種類の名前の生成Error;
pub use 道具の通信の変換def::道具の通信の変換;
pub use 道具の通信の変換の登録簿def::{道具の登録Error, 道具の通信の変換の登録簿, 道具の通信の変換の登録簿のビルダー};
pub use 開いている編集ファイルの識別子の番号def::開いている編集ファイルの識別子の番号;

#[path = "使用中のプロジェクト置き場def.rs"]
mod 使用中のプロジェクト置き場def;

#[path = "置き場の受け付けdef.rs"]
mod 置き場の受け付けdef;
