//! @explain DLLの内側のエラーやpanicを、そのDLLの寿命から独立したエラーへ変換する。

use crate::ゲームのdllの操作kind::ゲームのDLLの操作Kind;
use crate::ビルドの照合Error;
use thiserror::Error;

/// @explain 読み込み器の公開APIが返す失敗。DLL の関数の表や借用を持たない。
#[derive(Debug, Error)]
pub enum ゲームのDLLの操作Error {
    /// @explain DLL を読み込む前の照合で断った。
    #[error(transparent)]
    照合(#[from] ビルドの照合Error),
    /// @explain OS の読み込み、公開名の検索、または取り外しの失敗。
    #[error("ゲームの DLL の{操作}に失敗した: {理由}")]
    ライブラリ {
        操作: ゲームのDLLの操作Kind,
        理由: String,
    },
    /// @explain 入口の関数、一覧、または世界実行の生成が panic した。
    #[error("ゲームの DLL の呼び出しが panic した: {本文}")]
    呼び出しのpanic {
        /// @explain DLL を外す前に写した本文。
        本文: String,
    },
    /// @explain 入口や世界実行を捨てる処理が panic した。
    #[error("ゲームの DLL の後始末が panic した。エディターを再起動する必要がある: {本文}")]
    後始末のpanic {
        /// @explain DLL を外す前に写した本文。
        本文: String,
    },
    /// @explain 前の後始末の失敗があり、安全に新しい DLL を読み込めない。
    #[error("外せない DLL があるためエディターを再起動する必要がある: {理由}")]
    外せないDLLがある {
        /// @explain 最初に外せなくなった理由。
        理由: String,
    },
    /// @explain 一覧に無い選択肢を入口へ渡した。
    #[error("再生の選択肢が見つからない: {理由}")]
    選択肢 {
        /// @explain ゲームの側から所有する文字列へ写した理由。
        理由: String,
    },
}
