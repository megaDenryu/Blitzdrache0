//! @explain @purpose 入口の実行係: 検収の入口1本を子プロセスとして1回走らせ、そのあいだにコード健康診断の出力の木へ書かれたファイルと、
//! 入口が書いた報告の項目を採る操作サービス。自分の実行ファイルと、走査の範囲(出力の木の根と照合先)を保持する。
//!
//! 子プロセスとして走らせるのは、入口の標準出力を報告の項目として読むためと、入口が失敗しても残りの入口を続けるためである。
//! 走らせた入口の標準出力と標準エラーは、照合先へ回ごとのログとして残す。照合が落ちたとき、
//! どの入口が何を書いたかを後から読むためである。出力を溜めてから書くため、入口が走っているあいだ端末は無音になる。
//! そのため走らせる前に、どの入口の何回目を走らせるかを端末へ告げる。

use blitz_file::絶対ファイルパス;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::SystemTime;

use super::入口の出力def::入口の出力;
use super::報告の項目def::報告の項目;
use super::更新されたファイルの走査::更新されたファイルの走査;
use super::検収の入口def::検収の入口;
use super::照合error::描画の出力の照合Error;
use super::照合フォルダーdef::照合先;
use super::走査の範囲def::走査の範囲;
use crate::verify::コード健康診断の出力ルート;

// @purpose 入口を何のために走らせるか。ログのファイル名を回ごとに分け、基準を採る2回のログが互いを上書きしないようにする。
#[derive(Debug, Clone, Copy)]
pub(super) enum 実行の回 {
    基準を採る一回目,
    基準を採る二回目,
    照合,
}

impl 実行の回 {
    pub(super) fn ログの名前の接尾辞(self) -> &'static str {
        match self {
            Self::基準を採る一回目 => "record_1",
            Self::基準を採る二回目 => "record_2",
            Self::照合 => "compare",
        }
    }
}

pub(super) struct 入口の実行係 {
    自分の実行ファイル: PathBuf,
    範囲: 走査の範囲,
}

impl 入口の実行係 {
    #[cfg(test)]
    pub(super) fn 起動しないテストの範囲で作る(範囲: 走査の範囲) -> Self {
        Self {
            自分の実行ファイル: std::path::PathBuf::from("blitzdrache0-この名前の実行ファイルは存在しない"),
            範囲,
        }
    }

    pub(super) fn try_new(出力ルート: &コード健康診断の出力ルート) -> Result<Self, 描画の出力の照合Error> {
        let 自分の実行ファイル = std::env::current_exe().map_err(描画の出力の照合Error::自分の実行ファイルの場所を読めなかった)?;
        Ok(Self {
            自分の実行ファイル,
            範囲: 走査の範囲::照合先を除いて作る(出力ルート),
        })
    }

    // @contract 基準の表を置く場所。入口の走査はここを辿らない。
    pub(super) fn 照合先(&self) -> &照合先 {
        self.範囲.照合先()
    }

    pub(super) fn try_走らせて出力を採る(&self, 入口: 検収の入口, 回: 実行の回) -> Result<入口の出力, 描画の出力の照合Error> {
        println!("[xtask] render-digest: {入口}を走らせる({})", 回.ログの名前の接尾辞());
        let 起点 = SystemTime::now();
        let 子の出力 = Command::new(&self.自分の実行ファイル)
            .arg(入口.コマンド名())
            .stdin(Stdio::null())
            .output()
            .map_err(|誤り| 描画の出力の照合Error::入口を起動できなかった { 入口, 誤り })?;
        let 本文 = [子の出力.stdout.as_slice(), 子の出力.stderr.as_slice()].concat();
        let ログ = self.try_ログを残す(入口, 回, &本文)?;
        if !子の出力.status.success() {
            return Err(描画の出力の照合Error::入口が失敗した {
                入口, 終了の状態: 子の出力.status, ログ
            });
        }
        let 走査 = 更新されたファイルの走査::try_木の下を走査する(&self.範囲, 起点)?;
        println!("[xtask] render-digest: {入口}の出力のうち、対象の拡張子でないファイルと生成台帳の{}本を照合の対象から外した", 走査.対象外にした本数());
        Ok(入口の出力::new(走査.見つけたファイルの表へ移す(), 報告の項目::出力の文字列から抜き出す(&String::from_utf8_lossy(&本文))))
    }

    fn try_ログを残す(&self, 入口: 検収の入口, 回: 実行の回, 本文: &[u8]) -> Result<絶対ファイルパス, 描画の出力の照合Error> {
        let パス = self.照合先().ログのパス(入口, 回);
        パス
            .try_親のディレクトリを作って一時ファイル経由で書き込む(本文)
            .map_err(|誤り| 描画の出力の照合Error::ログを書けなかった { パス: パス.clone(), 誤り })?;
        Ok(パス)
    }
}
