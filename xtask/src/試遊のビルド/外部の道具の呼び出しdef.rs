//! @explain @purpose @contract 外部の道具の呼び出し: 名前を付けた外部の道具(cargo・rustc)の命令を1回走らせ、標準出力を文字列で受け取る。
//!
//! 失敗の文言に道具の名前を載せるため、命令と名前を組にして持つ。標準エラーは、呼び出し側が命令に流し方を決めていなければ捕まえて失敗の文言に載せる。

use std::process::Command;

use super::外部の道具の呼び出しerror::外部の道具の呼び出しError;

pub(super) struct 外部の道具の呼び出し {
    道具: &'static str, // 失敗の文言に出す道具の名前
    命令: Command,
}

impl 外部の道具の呼び出し {
    pub(super) fn new(道具: &'static str, 命令: Command) -> Self {
        Self { 道具, 命令 }
    }

    /// @explain 命令を走らせ、成功したときの標準出力をUTF-8の文字列で返す。
    pub(super) fn try_read標準出力(mut self) -> Result<String, 外部の道具の呼び出しError> {
        let 道具 = self.道具;
        let 出力 = self.命令.output().map_err(|エラー| 外部の道具の呼び出しError::起動できなかった { 道具, エラー })?;
        if !出力.status.success() {
            return Err(外部の道具の呼び出しError::失敗した {
                道具,
                終了状態: 出力.status.to_string(),
                標準エラー: String::from_utf8_lossy(&出力.stderr).into_owned(),
            });
        }
        String::from_utf8(出力.stdout).map_err(|_| 外部の道具の呼び出しError::出力を読めない {
            道具,
            事由: String::from("標準出力がUTF-8でない"),
        })
    }
}
