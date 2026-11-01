//! 材料のソースルートのファイル: 開発中のビルドの置き場の中の、リポジトリの `assets` の絶対パスを1行で書いたファイル1つ。ファイル名は `置き場のパスの宣言` が持ち、ここは読み書きだけを行う。
//!
//! ファイルの形(絶対パス1行)は、書く処理と読む処理の両方をここに置いて1か所で持つ。
//! 置き場のパスは、呼び出し側のコンポジションルートが `開発中のビルド置き場のパス::ルートから組み立てる` で組んで渡す。

use std::io::ErrorKind;
use std::path::Path;

use blitz_file::{絶対ディレクトリパス, 絶対ファイルパス};

use super::材料のソースルートのreaderrordef::材料のソースルートのreadError;
use super::材料のソースルートのwriteerrordef::材料のソースルートのwriteError;
use super::置き場のパスの宣言::開発中のビルド置き場のパス;

/// 置き場の中の材料のソースルートのファイル。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 材料のソースルートのファイル {
    パス: 絶対ファイルパス,
}

impl 材料のソースルートのファイル {
    /// コンポジションルートが組んだ置き場のパスから、その中のファイルを指す。ファイルが在るかは問わない。
    pub fn from置き場(置き場: &開発中のビルド置き場のパス) -> Self {
        Self {
            パス: 置き場.材料のソースルートのファイル().clone(),
        }
    }

    /// 材料のソースルートを1行で書く。内容が同じなら書き直さず、違えば一時ファイル経由で書く。置き場のディレクトリが無ければ作る。ビルドの記録より先に書けるようにするためである。
    pub fn try_write材料のソースルート(&self, 材料のソースルート: &絶対ディレクトリパス) -> Result<(), 材料のソースルートのwriteError> {
        self.try_write変わった中身(材料のソースルート).map_err(|事由| 材料のソースルートのwriteError::fromファイルと事由(self.パス.clone(), 事由))
    }

    fn try_write変わった中身(&self, 材料のソースルート: &絶対ディレクトリパス) -> Result<(), String> {
        let 表記 = 材料のソースルート.外部の道具へ渡すパス().to_str().filter(|表記| !表記.contains('\n') && !表記.contains('\r'));
        let 本文 = format!("{}\n", 表記.ok_or("材料のソースルートをUTF-8の1行で表せない")?);
        match self.パス.try_文字列として読む() {
            Ok(既存の本文) if 既存の本文 == 本文 => return Ok(()),
            Ok(_) => {}
            Err(原因) if 原因.kind() == ErrorKind::NotFound => {}
            Err(原因) => return Err(原因.to_string()),
        }
        self.パス.try_親のディレクトリを作って一時ファイル経由で書き込む(本文.as_bytes()).map_err(|原因| 原因.to_string())
    }

    /// 記された材料のソースルートを読む。ファイルの不在・読み取り失敗・絶対パス1行でない中身・指すディレクトリの不在を型で分けて断る。相対パスは絶対パスへ補わない。
    pub fn try_read材料のソースルート(&self) -> Result<絶対ディレクトリパス, 材料のソースルートのreadError> {
        let 本文 = self.パス.try_文字列として読む().map_err(|原因| match 原因.kind() {
            ErrorKind::NotFound => 材料のソースルートのreadError::ファイルが無い(self.パス.clone()),
            _ => 材料のソースルートのreadError::ファイルを読めなかった { ファイル: self.パス.clone(), 原因 },
        })?;
        let mut 行の並び = 本文.lines();
        let 表記 = 行の並び.next().filter(|表記| Path::new(表記).is_absolute());
        let Some(表記) = 表記.filter(|_| 行の並び.next().is_none()) else {
            return Err(材料のソースルートのreadError::中身が絶対パスでない(self.パス.clone()));
        };
        let ディレクトリ = 絶対ディレクトリパス::try_from開発中のビルドに記されたパス(表記).map_err(材料のソースルートのreadError::絶対パスを作れなかった)?;
        if !ディレクトリ.在るか() {
            return Err(材料のソースルートのreadError::指すディレクトリが無い(ディレクトリ));
        }
        Ok(ディレクトリ)
    }
}
