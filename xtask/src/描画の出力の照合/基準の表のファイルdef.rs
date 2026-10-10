//! 基準の表のファイル: ラベル1つの基準の表を書くテキストのファイルと、その書式。
//!
//! 書式は1行目に書式の宣言を置き、入口ごとに「入口 <コマンド名>」の行に続けて、ファイル1本につき
//! 「ファイル <16桁の16進の内容ハッシュ> <斜線で区切った相対パス>」、報告の項目1件につき「報告 <項目>」の行を並べる。
//! 人が開いて2つの表の差を目で追えるようにテキストにする。読み戻すときは、知らない入口・同じ入口の2度目・
//! 同じファイルや項目の2度目・どの形にも当たらない行を、行番号を添えて書式の破れにする。黙って読み飛ばさない。

#[path = "基準の表のファイルdef/基準の表の読み取りdef.rs"]
mod 基準の表の読み取りdef;
#[cfg(test)]
#[path = "基準の表のファイルdef/書式の破れtests.rs"]
mod 書式の破れtests;
#[cfg(test)]
#[path = "基準の表のファイルdef/読み書きtests.rs"]
mod 読み書きtests;
use blitz_file::絶対ファイルパス;
use 基準の表の読み取りdef::基準の表の読み取り;

use super::照合の置き場def::照合の置き場;

use super::基準のラベルdef::基準のラベル;
use super::基準の表def::基準Map;

use super::照合errordef::描画の出力の照合Error;

const 書式の宣言: &str = "render-digest-table 1";
const 入口の行の見出し語: &str = "入口 ";
const ファイルの行の見出し語: &str = "ファイル ";
const 報告の行の見出し語: &str = "報告 ";

pub(super) struct 基準の表のファイル(絶対ファイルパス);

impl 基準の表のファイル {
    pub(super) fn ラベルから指す(置き場: &照合の置き場, ラベル: &基準のラベル) -> Self {
        Self(置き場.基準の表のパス(ラベル))
    }

    pub(super) fn 表示用の表記(&self) -> String {
        self.0.to_string()
    }

    pub(super) fn try_書く(&self, 表: &基準Map) -> Result<(), 描画の出力の照合Error> {
        let mut 本文 = format!("{書式の宣言}\n");
        for (入口, 出力) in 表.入口を並べる() {
            本文.push_str(&format!("{入口の行の見出し語}{入口}\n"));
            for (相対パス, 値) in 出力.ファイルを並べる() {
                本文.push_str(&format!("{ファイルの行の見出し語}{} {相対パス}\n", 値.to十六進の文字列()));
            }
            for 項目 in 出力.報告を並べる() {
                本文.push_str(&format!("{報告の行の見出し語}{}\n", 項目.文字列()));
            }
        }
        self.0
            .try_親のディレクトリを作って一時ファイル経由で書き込む(本文.as_bytes())
            .map_err(|誤り| 描画の出力の照合Error::表を書けなかった { パス: self.0.clone(), 誤り })
    }

    pub(super) fn try_読む(&self) -> Result<基準Map, 描画の出力の照合Error> {
        let 本文 = self.0.try_文字列として読む().map_err(|誤り| 描画の出力の照合Error::表を読めなかった { パス: self.0.clone(), 誤り })?;
        基準の表の読み取り::fromファイル(&self.0).try_本文を読む(&本文)
    }
}
