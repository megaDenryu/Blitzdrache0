//! @proof @purpose 形を持たない木のコマンドの確認Error: 木Commandを形を持たない木へ当てられない理由。形を作るか指すコマンドは、内側のプレハブの確認へ通す前に断る。

use blitz_design::{MValueObject, M不変Data};

use crate::プレハブのコマンドの確認Error;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum 形を持たない木のコマンドの確認Error {
    /// @proof 形を作るか指すコマンド(形を持つ物を作る・形のコンポーネントを付ける・形の名前を付ける・形をこのゲームオブジェクトだけのものにする)である。
    #[error("形を持たない木では「{操作の名前}」はできない")]
    形を使うコマンド {
        操作の名前: &'static str,
    },
    #[error("{0}")]
    確認に落ちた(#[from] プレハブのコマンドの確認Error),
}

impl M不変Data for 形を持たない木のコマンドの確認Error {}
impl MValueObject for 形を持たない木のコマンドの確認Error {}
