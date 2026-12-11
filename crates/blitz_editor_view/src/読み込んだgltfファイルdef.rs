//! 読み込んだglTFファイルは、層6がパネルへ渡す glTF ファイルの値であり、外部の参照を読む起点を持つ。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::{相対ファイルパス, 絶対ディレクトリパス, 絶対ファイルパス};

use crate::外部の参照の読み込みError;

#[cfg(test)]
#[path = "gltfの参照を読む足場tests.rs"]
mod gltfの参照を読む足場tests;

/// 読み込んだglTFファイルとは、利用者が選んだ glTF ファイルの、拡張子を除いた名前とバイト列と親のフォルダーの組のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 読み込んだglTFファイル {
    名前: String,
    バイト列: Vec<u8>,
    フォルダー: 絶対ディレクトリパス,
}

impl M不変Data for 読み込んだglTFファイル {}
impl MValueObject for 読み込んだglTFファイル {}

impl 読み込んだglTFファイル {
    /// 選んだファイルのパスと、読んだバイト列から作る。
    pub fn fromファイルのパスとバイト列(ファイル: &絶対ファイルパス, バイト列: Vec<u8>) -> Self {
        Self {
            名前: ファイル.拡張子を除いたファイル().名前の表記(),
            バイト列,
            フォルダー: ファイル.親のディレクトリ(),
        }
    }

    /// 拡張子を除いたファイルの名前。
    pub fn 名前(&self) -> &str {
        &self.名前
    }

    /// ファイルから読み込んだバイト列。
    pub fn バイト列(&self) -> &[u8] {
        &self.バイト列
    }

    /// 符号化を戻した参照の表記を相対ファイルパスとして読み、選んだファイルのフォルダーの下に実体があるファイルの中身を返す。
    pub fn try_外部の参照を読む(&self, 相対パスの表記: &str) -> Result<Vec<u8>, 外部の参照の読み込みError> {
        let 相対パス = 相対ファイルパス::try_from斜線で区切った表記(相対パスの表記)?;
        let 参照先 = self.フォルダー.相対ファイルパスを繋ぐ(&相対パス);
        let 実体 = 参照先.try_ディレクトリの下にある実体(&self.フォルダー)?.ok_or(外部の参照の読み込みError::フォルダーの外)?;
        Ok(実体.try_readバイト列()?)
    }
}
