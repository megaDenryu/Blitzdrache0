//! @explain エディターチャンクソースの読み取りの検査が共通して使う材料。検査ごとのディレクトリ・高さ格子と重み格子の素材・ソースの本文を置いて読む手順をここが所有する。

#![allow(clippy::unwrap_used)]

use blitz_file::絶対ディレクトリパス;

use crate::エディターチャンク::エディターチャンクソース;
use crate::地表材質::weights::地表材質の重み格子を格納する;
use blitz_terrain_bake::{地表材質の重み格子, 地表材質の重み格子諸元};

pub(crate) const 一辺の標本数: u32 = 3;

/// @purpose 検査ごとに別の場所へ書くのは、同じ名前のファイルを並行実行の検査どうしが上書きし合わないためである。
pub(crate) fn 検査ディレクトリを用意する(名前: &str) -> 絶対ディレクトリパス {
    crate::テストツール::テストディレクトリtest準備::作り直す(&format!("editor_chunk_source_{名前}"))
}

pub(crate) fn 高さ格子を置く(ディレクトリ: &絶対ディレクトリパス) {
    let 諸元 = blitz_terrain_bake::高さ格子諸元::try_new(2, 1, 4.0).unwrap();
    let 標本数 = usize::try_from(諸元.標本数()).unwrap();
    let 格子 = blitz_terrain_bake::高さ格子::try_new(諸元, vec![blitz_math::メートル::new(0.0); 標本数]).unwrap();
    crate::テストツール::テストディレクトリtest準備::直下のファイル(ディレクトリ, "地形.heightgrid")
        .try_一時ファイル経由で書き込む(&crate::高さ格子のソース形式::高さ格子を格納する(&格子))
        .unwrap();
}

pub(crate) fn 重み格子を置く(ディレクトリ: &絶対ディレクトリパス) {
    let 諸元 = 地表材質の重み格子諸元::try_new(一辺の標本数).unwrap();
    let 標本数 = usize::try_from(一辺の標本数 * 一辺の標本数).unwrap();
    let mut 重み一覧 = Vec::new();
    for _ in 0..標本数 {
        重み一覧.extend_from_slice(&[0, 0, 255, 0]);
    }
    let 格子 = 地表材質の重み格子::try_new(諸元, 重み一覧).unwrap();
    crate::テストツール::テストディレクトリtest準備::直下のファイル(ディレクトリ, "材質.surfaceweights")
        .try_一時ファイル経由で書き込む(&地表材質の重み格子を格納する(&格子))
        .unwrap();
}

pub(crate) fn ソースを置いて読む(名前: &str, 本文: &str, 重みを置くか: bool) -> エディターチャンクソース {
    let ディレクトリ = 検査ディレクトリを用意する(名前);
    高さ格子を置く(&ディレクトリ);
    if 重みを置くか {
        重み格子を置く(&ディレクトリ);
    }
    let ソースパス = crate::テストツール::テストディレクトリtest準備::直下のファイル(&ディレクトリ, "チャンク.json");
    ソースパス.try_一時ファイル経由で書き込む(本文.as_bytes()).unwrap();
    エディターチャンクソース::try_ファイルから読む(&ソースパス).unwrap()
}
