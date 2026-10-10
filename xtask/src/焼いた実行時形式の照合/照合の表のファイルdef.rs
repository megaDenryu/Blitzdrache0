//! 照合の表のファイル: ラベル1つの内容ハッシュの表を書くテキストのファイルと、その書式。
//!
//! 書式は1行目に書式の宣言を置き、2行目から1ファイルにつき「16桁の16進の内容ハッシュ、空白1つ、斜線で区切った相対パス」の
//! 1行を相対パスの昇順で並べる。人が開いて2つの表の差を目で追えるようにテキストにする。
//! 相対パスの区切りを斜線へ揃えるのは、同じ表を別のPCで読んでも同じ相対パスになるためである。
//! 表は焼き先の置き場と別の置き場へ置く。焼き先は照合のたびに空にするため、そこへ置くと基準の表が消える。

use blitz_asset_compiler::内容ハッシュ;
use blitz_file::{相対ファイルパス, 絶対ファイルパス};

use super::照合のエラー::焼いた実行時形式の照合Error;
use super::照合のラベルdef::照合のラベル;
use crate::verify::検証の出力ルート;
use crate::ファイルごとの内容ハッシュの表::ファイルごとの内容ハッシュMap;

const 書式の宣言: &str = "bake-digest-table 1";

pub(super) struct 照合の表のファイル(絶対ファイルパス);

impl 照合の表のファイル {
    pub(super) fn try_ラベルから指す(出力ルート: &検証の出力ルート, ラベル: &照合のラベル) -> Result<Self, 焼いた実行時形式の照合Error> {
        let ファイル = 出力ルート
            .置き場()
            .焼いた実行時形式の照合の表()
            .表(ラベル)
            .map_err(|理由| 焼いた実行時形式の照合Error::ラベルを名前にできない { ラベル: ラベル.to_string(), 理由 })?;
        Ok(Self(ファイル))
    }

    pub(super) fn 表示用の表記(&self) -> String {
        self.0.to_string()
    }

    pub(super) fn try_書く(&self, 表: &ファイルごとの内容ハッシュMap) -> Result<(), 焼いた実行時形式の照合Error> {
        let mut 本文 = format!("{書式の宣言}\n");
        for (相対パス, 値) in 表.項目を並べる() {
            本文.push_str(&format!("{} {相対パス}\n", 値.to十六進の文字列()));
        }
        self.0.try_親のディレクトリを作って一時ファイル経由で書き込む(本文.as_bytes()).map_err(|誤り| self.to表を書けなかったerror(誤り))
    }

    pub(super) fn try_読む(&self) -> Result<ファイルごとの内容ハッシュMap, 焼いた実行時形式の照合Error> {
        let 本文 = self.0.try_文字列として読む().map_err(|誤り| 焼いた実行時形式の照合Error::表を読めなかった { パス: self.0.clone(), 誤り })?;
        let mut 行の並び = 本文.lines().enumerate();
        match 行の並び.next() {
            Some((_, 宣言)) if 宣言 == 書式の宣言 => {}
            _ => return Err(self.to表の書式違反のerror(1)),
        }
        let mut 項目の並び = Vec::new();
        for (位置, 行) in 行の並び {
            let (値, 相対パス) = 行.split_once(' ').ok_or_else(|| self.to表の書式違反のerror(位置 + 1))?;
            let 値 = 内容ハッシュ::from十六進の文字列(値).ok_or_else(|| self.to表の書式違反のerror(位置 + 1))?;
            let 相対パス = 相対ファイルパス::try_from斜線で区切った表記(相対パス).map_err(|_| self.to表の書式違反のerror(位置 + 1))?;
            項目の並び.push((相対パス, 値));
        }
        Ok(ファイルごとの内容ハッシュMap::try_from項目の並び(項目の並び)?)
    }

    fn to表を書けなかったerror(&self, 誤り: std::io::Error) -> 焼いた実行時形式の照合Error {
        焼いた実行時形式の照合Error::表を書けなかった { パス: self.0.clone(), 誤り }
    }

    fn to表の書式違反のerror(&self, 行番号: usize) -> 焼いた実行時形式の照合Error {
        焼いた実行時形式の照合Error::表の書式が違う { パス: self.0.clone(), 行番号 }
    }
}
