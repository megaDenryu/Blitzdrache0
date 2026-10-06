//! 照合の表のファイル: ラベル1つの内容ハッシュの表を書くテキストのファイルと、その書式。
//!
//! 書式は1行目に書式の宣言を置き、2行目から1ファイルにつき「16桁の16進の内容ハッシュ、空白1つ、斜線で区切った相対パス」の
//! 1行を相対パスの昇順で並べる。人が開いて2つの表の差を目で追えるようにテキストにする。
//! 相対パスの区切りを斜線へ揃えるのは、同じ表を別のPCで読んでも同じ相対パスになるためである。
//! 表は焼き先の置き場と別の置き場へ置く。焼き先は照合のたびに空にするため、そこへ置くと基準の表が消える。

use std::path::{Path, PathBuf};

use blitz_asset_compiler::内容ハッシュ;

use super::照合のエラー::焼いた実行時形式の照合のエラー;
use super::照合のラベルの定義::照合のラベル;
use crate::verify::{検証の出力の置き場名, 検証の出力ルート};
use crate::ファイルごとの内容ハッシュの表::ファイルごとの内容ハッシュの表;

const 表の置き場: 検証の出力の置き場名 = 検証の出力の置き場名::生成する("bake_digest_tables");
const 書式の宣言: &str = "bake-digest-table 1";

pub(super) struct 照合の表のファイル(PathBuf);

impl 照合の表のファイル {
    pub(super) fn ラベルから指す(ラベル: &照合のラベル) -> Self {
        Self(検証の出力ルート::既定().名前が指す置き場(表の置き場).join(ラベル.表のファイル名()))
    }

    pub(super) fn 表示用の表記(&self) -> String {
        self.0.display().to_string()
    }

    pub(super) fn 書く(&self, 表: &ファイルごとの内容ハッシュの表) -> Result<(), 焼いた実行時形式の照合のエラー> {
        let mut 本文 = format!("{書式の宣言}\n");
        for (相対パス, 値) in 表.項目を並べる() {
            本文.push_str(&format!("{} {}\n", 値.十六進の文字列を作る(), 斜線で区切った相対パス(相対パス)?));
        }
        if let Some(親) = self.0.parent() {
            std::fs::create_dir_all(親).map_err(|誤り| self.表を書けなかったエラーにする(誤り))?;
        }
        std::fs::write(&self.0, 本文).map_err(|誤り| self.表を書けなかったエラーにする(誤り))
    }

    pub(super) fn 読む(&self) -> Result<ファイルごとの内容ハッシュの表, 焼いた実行時形式の照合のエラー> {
        let 本文 = std::fs::read_to_string(&self.0).map_err(|誤り| 焼いた実行時形式の照合のエラー::表を読めなかった { パス: self.0.clone(), 誤り })?;
        let mut 行の並び = 本文.lines().enumerate();
        match 行の並び.next() {
            Some((_, 宣言)) if 宣言 == 書式の宣言 => {}
            _ => return Err(self.表の書式違反のエラーにする(1)),
        }
        let mut 項目の並び = Vec::new();
        for (位置, 行) in 行の並び {
            let (値, 相対パス) = 行.split_once(' ').ok_or_else(|| self.表の書式違反のエラーにする(位置 + 1))?;
            let 値 = 内容ハッシュ::十六進の文字列から復元する(値).ok_or_else(|| self.表の書式違反のエラーにする(位置 + 1))?;
            項目の並び.push((PathBuf::from(相対パス), 値));
        }
        Ok(ファイルごとの内容ハッシュの表::項目の並びから作る(項目の並び)?)
    }

    fn 表を書けなかったエラーにする(&self, 誤り: std::io::Error) -> 焼いた実行時形式の照合のエラー {
        焼いた実行時形式の照合のエラー::表を書けなかった { パス: self.0.clone(), 誤り }
    }

    fn 表の書式違反のエラーにする(&self, 行番号: usize) -> 焼いた実行時形式の照合のエラー {
        焼いた実行時形式の照合のエラー::表の書式が違う { パス: self.0.clone(), 行番号 }
    }
}

// 相対パスを斜線で区切った文字列にする。UTF-8で表せない成分を持つパスは表の行に書けないため破れにする。
fn 斜線で区切った相対パス(相対パス: &Path) -> Result<String, 焼いた実行時形式の照合のエラー> {
    let mut 成分の並び = Vec::new();
    for 成分 in 相対パス.components() {
        let 文字列 = 成分.as_os_str().to_str().ok_or_else(|| 焼いた実行時形式の照合のエラー::表へ書けないパス { パス: 相対パス.to_path_buf() })?;
        成分の並び.push(文字列);
    }
    Ok(成分の並び.join("/"))
}
