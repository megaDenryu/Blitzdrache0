//! 更新されたファイルの走査: 検収の入口1本を走らせているあいだに、検証の出力の木の下へ書かれたファイルを集め、
//! 1本ずつ内容ハッシュへ畳む工程。受け取るのは走査の範囲と走らせ始めた時刻、返すのは相対パスから内容ハッシュへの表である。
//!
//! 入口ごとの置き場の名前を並べずに更新の時刻で拾うのは、入口が書く置き場が入口の内部で決まり、並べた一覧が入口の変更に
//! 追いつかなくなるためである。照合の対象を拡張子で決め、対象外にしたファイルの本数を数えて返す。
//! 対象の拡張子は、生の画素(`raw`・`size`・`hdr32`・`depth32`)と数値の表(`bin`・`tsv`・`csv`・`txt`)である。
//! PNGは同じコードでも回ごとに中身が変わるため対象にしない。生成台帳は実行ファイルの内容ハッシュを書き込むため対象にしない。
//! cargoのビルドの中間データの置き場は辿らない。そこにある`bin`はビルドの途中状態であり、描画の出力ではないためである。

use std::collections::BTreeMap;
use std::path::Path;
use std::time::SystemTime;

use blitz_asset_compiler::{内容ハッシュ, 生成台帳のファイル};

use super::出力の相対パスの定義::出力の相対パス;
use super::照合のエラーの定義::描画の出力の照合のエラー;
use super::走査の範囲の定義::走査の範囲;
#[cfg(test)]
#[path = "更新されたファイルの走査/走査の試験.rs"]
mod 走査の試験;

const 照合する拡張子: [&str; 8] = ["raw", "size", "hdr32", "depth32", "bin", "tsv", "csv", "txt"];
const 辿らないビルドの中間データの置き場: [&str; 4] = ["deps", "build", "incremental", ".fingerprint"];

pub(super) struct 更新されたファイルの走査<'範囲> {
    範囲: &'範囲 走査の範囲,
    起点: SystemTime,
    見つけたファイル: BTreeMap<出力の相対パス, 内容ハッシュ>,
    対象外にした本数: usize,
}

impl<'範囲> 更新されたファイルの走査<'範囲> {
    pub(super) fn 木の下を走査する(範囲: &'範囲 走査の範囲, 起点: SystemTime) -> Result<Self, 描画の出力の照合のエラー> {
        let mut 走査 = Self {
            範囲,
            起点,
            見つけたファイル: BTreeMap::new(),
            対象外にした本数: 0,
        };
        走査.ディレクトリを辿る(範囲.木の根())?;
        Ok(走査)
    }

    pub(super) fn 対象外にした本数(&self) -> usize {
        self.対象外にした本数
    }

    pub(super) fn 見つけたファイルの表へ移す(self) -> BTreeMap<出力の相対パス, 内容ハッシュ> {
        self.見つけたファイル
    }

    fn ディレクトリを辿る(&mut self, ディレクトリ: &Path) -> Result<(), 描画の出力の照合のエラー> {
        let 読めなかった = |誤り| 描画の出力の照合のエラー::木を読めなかった {
            パス: ディレクトリ.to_path_buf(), 誤り
        };
        for 項目 in std::fs::read_dir(ディレクトリ).map_err(読めなかった)? {
            let パス = 項目.map_err(読めなかった)?.path();
            if パス.is_dir() {
                if self.辿るディレクトリか(&パス) {
                    self.ディレクトリを辿る(&パス)?;
                }
                continue;
            }
            self.ファイルを調べる(&パス)?;
        }
        Ok(())
    }

    fn 辿るディレクトリか(&self, パス: &Path) -> bool {
        let ビルドの中間データか = パス.file_name().and_then(|名前| 名前.to_str()).is_some_and(|名前| 辿らないビルドの中間データの置き場.contains(&名前));
        !ビルドの中間データか && パス != self.範囲.照合の置き場().パス()
    }

    fn ファイルを調べる(&mut self, パス: &Path) -> Result<(), 描画の出力の照合のエラー> {
        let 更新の時刻 = std::fs::metadata(パス)
            .and_then(|情報| 情報.modified())
            .map_err(|誤り| 描画の出力の照合のエラー::木を読めなかった { パス: パス.to_path_buf(), 誤り })?;
        if 更新の時刻 < self.起点 {
            return Ok(());
        }
        let 対象の拡張子か = パス.extension().and_then(|拡張子| 拡張子.to_str()).is_some_and(|拡張子| 照合する拡張子.contains(&拡張子));
        if !対象の拡張子か || 生成台帳のファイル::生成台帳を指すパスか(パス) {
            self.対象外にした本数 += 1;
            return Ok(());
        }
        let 相対パス = パス
            .strip_prefix(self.範囲.木の根())
            .ok()
            .and_then(出力の相対パス::相対パスから作る)
            .ok_or_else(|| 描画の出力の照合のエラー::相対パスで表せない { パス: パス.to_path_buf() })?;
        let 畳んだ値 = 内容ハッシュ::ファイルの中身から求める(パス).map_err(描画の出力の照合のエラー::ファイルを畳めなかった)?;
        self.見つけたファイル.insert(相対パス, 畳んだ値);
        Ok(())
    }
}
