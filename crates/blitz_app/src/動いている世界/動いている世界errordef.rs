//! 動いている世界の木が返す型付きエラー。木の中のコードが作る失敗だけを持ち、起動引数や`blitz_app`の他の部品の失敗を含めない。
//! `起動Error`はこの型を`#[error(transparent)]`の選択肢で包み、文言を変えない。木の中だけが作る選択肢は`起動Error`へ置かず、
//! 木の外も作る選択肢は両方に同じ文言で持つ。

use thiserror::Error;

#[derive(Debug, Error)]
pub(crate) enum 動いている世界Error {
    #[error("レンダラーの生成・描画に失敗した: {0}")]
    レンダラー失敗(#[from] blitz_render::レンダラーError),
    #[error("遮蔽で決めた表示距離へカメラを書き換えられない: {0}")]
    カメラの表示距離不正(#[from] blitz_engine::表示距離の書き換えError),
}
