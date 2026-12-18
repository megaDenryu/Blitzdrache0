//! @explain @purpose 組み立て中のプレハブ: 空の見た目のプレハブへ、プレハブのコマンドを確認しながら1つずつ当てて組み上げる、途中のプレハブ。
//! エディターが利用者の操作を適用するのと同じコマンドと確認を通すため、書いたプレハブは、エディターが開いて編集できる形になる。

use blitz_editor_core::{アセットの識別子, 編集できるファイル};
use blitz_prefab_editing_core::{ゲームオブジェクトの識別子, プレハブ, プレハブCommand, 兄弟の中の添字, 新しいゲームオブジェクトの中身, 木Command};

use crate::見た目のプレハブの書き出しError;

/// @explain 組み立て中のプレハブとは、見た目のプレハブを組み上げる途中の、プレハブと名前の組のことである。名前は、確認に落ちたときの失敗の文に書く。
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct 組み立て中のプレハブ {
    プレハブ: プレハブ,
    名前: String,
}

impl 組み立て中のプレハブ {
    /// @explain 新しいプレハブから、箱だけの最初の形を消した、根の子が空のプレハブを作る。
    pub(crate) fn try_from識別子と名前(識別子: アセットの識別子, 名前: &str) -> Result<Self, 見た目のプレハブの書き出しError> {
        let 空にする = プレハブCommand::木(木Command::部分木を消す {
            ゲームオブジェクト: ゲームオブジェクトの識別子::from番号(1),
        });
        Self {
            プレハブ: プレハブ::fromアセットの識別子(識別子),
            名前: 名前.to_owned(),
        }
        .try_applyコマンド(空にする)
    }

    /// @explain @contract コマンドを確認して適用する。確認に落ちたら、適用せずに理由を返す。
    pub(crate) fn try_applyコマンド(self, コマンド: プレハブCommand) -> Result<Self, 見た目のプレハブの書き出しError> {
        let 書き換え = self.プレハブ.checkコマンド(&コマンド).map_err(|理由| 見た目のプレハブの書き出しError::プレハブを組む途中で確認に落ちた {
            名前: self.名前.clone(),
            理由: 理由.to_string(),
        })?;
        let (当てた後, _, _) = self.プレハブ.apply確認済みの書き換え(書き換え).分解する();
        Ok(Self {
            プレハブ: 当てた後, 名前: self.名前
        })
    }

    /// @explain 親の子の列の位置へ、ゲームオブジェクトを1つ置く。置いたゲームオブジェクトの識別子も返す。
    pub(crate) fn try_子を置く(
        self, 親: ゲームオブジェクトの識別子, 位置: 兄弟の中の添字, 中身: 新しいゲームオブジェクトの中身
    ) -> Result<(Self, ゲームオブジェクトの識別子), 見た目のプレハブの書き出しError> {
        let 識別子 = self.プレハブ.木().次に発行する識別子();
        let 組み立て = self.try_applyコマンド(プレハブCommand::木(木Command::ゲームオブジェクトを作る { 親, 位置, 識別子, 中身 }))?;
        Ok((組み立て, 識別子))
    }

    pub(crate) fn intoプレハブ(self) -> プレハブ {
        self.プレハブ
    }

    pub(crate) fn プレハブ(&self) -> &プレハブ {
        &self.プレハブ
    }
}
