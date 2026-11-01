//! 材料のソースルートの絶対パスを、開発中のビルド置き場のファイルへ記す境界。内容が同じなら書き直さない。

use std::io::{Error, ErrorKind};

use blitz_file::{絶対ディレクトリパス, 絶対ファイルパス};

use super::super::試遊のビルドerrordef::試遊のビルドError;

pub(super) struct 材料のソースルートの記載 {
    ファイル: 絶対ファイルパス,
    材料のソースルート: 絶対ディレクトリパス,
}

impl 材料のソースルートの記載 {
    pub(super) fn new(ファイル: 絶対ファイルパス, 材料のソースルート: 絶対ディレクトリパス) -> Self {
        Self { ファイル, 材料のソースルート }
    }

    pub(super) fn try_記す(&self) -> Result<(), 試遊のビルドError> {
        self.try_変わった中身を書く().map_err(|原因| 試遊のビルドError::材料のソースルートを記せなかった { ファイル: self.ファイル.clone(), 原因 })
    }

    fn try_変わった中身を書く(&self) -> Result<(), Error> {
        let 表記 = self.材料のソースルート.外部の道具へ渡すパス().to_str().filter(|表記| !表記.contains('\n') && !表記.contains('\r'));
        let 表記 = 表記.ok_or_else(|| Error::new(ErrorKind::InvalidData, "材料のソースルートをUTF-8の1行で表せない"))?;
        let 本文 = format!("{表記}\n");
        match self.ファイル.try_文字列として読む() {
            Ok(既存の本文) if 既存の本文 == 本文 => return Ok(()),
            Ok(_) => {}
            Err(原因) if 原因.kind() == ErrorKind::NotFound => {}
            Err(原因) => return Err(原因),
        }
        self.ファイル.try_一時ファイル経由で書き込む(本文.as_bytes())
    }
}
