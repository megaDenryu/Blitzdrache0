//! @explain プロジェクトフォルダーの外を指すリンクの準備。プロジェクトフォルダーの直下に、プロジェクトフォルダーの外のディレクトリを指すリンク(Windows ではジャンクション、unix ではシンボリックリンク)を作る。
#![allow(clippy::unwrap_used)]

use blitz_editor_core::{ディレクトリ名, 相対ディレクトリパス, 絶対ディレクトリパス};

pub(crate) const リンクの名前: &str = "抜け道";

// @explain プロジェクトフォルダーの直下にリンク `抜け道` を作り、プロジェクトフォルダーの隣に作り直した空のディレクトリ(プロジェクトフォルダーの名前に `_外` を付けたもの)を指させる。
pub(crate) fn プロジェクトフォルダーの外を指すリンクを作る(プロジェクトフォルダーのディレクトリ: &絶対ディレクトリパス) {
    let 外の名前 = ディレクトリ名::try_new(format!("{}_外", プロジェクトフォルダーのディレクトリ.名前の表記())).unwrap();
    let 外 = プロジェクトフォルダーのディレクトリ.親のディレクトリ().unwrap().相対ディレクトリパスを繋ぐ(&相対ディレクトリパス::根().ディレクトリ(外の名前));
    外.try_中身ごと消す().unwrap();
    外.try_ディレクトリを作る().unwrap();
    let リンク = プロジェクトフォルダーのディレクトリ.相対ディレクトリパスを繋ぐ(&相対ディレクトリパス::根().ディレクトリ(ディレクトリ名::new(リンクの名前)));
    リンクを作る(リンク.外部の道具へ渡すパス(), 外.外部の道具へ渡すパス());
}

#[cfg(windows)]
fn リンクを作る(リンク: &std::path::Path, 行き先: &std::path::Path) {
    let 出力 = std::process::Command::new("cmd").arg("/C").arg("mklink").arg("/J").arg(リンク).arg(行き先).output().unwrap();
    assert!(出力.status.success(), "ジャンクションを作れない: {}", String::from_utf8_lossy(&出力.stderr));
}

#[cfg(unix)]
fn リンクを作る(リンク: &std::path::Path, 行き先: &std::path::Path) {
    std::os::unix::fs::symlink(行き先, リンク).unwrap();
}
