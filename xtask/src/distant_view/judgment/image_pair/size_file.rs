//! 採取が書き出したファイルをそのまま読む工程。受け取るのはファイルのパス、返すのは寸法の対かバイト列である。
//!
//! 寸法の行を読む口を分けて持つのは、幅と高さが並んでいないことと数として読めないことを別の破れで名指すためである。
//! 前者は書き出しがまだ走っていない印であり、後者は書き出しの書式が変わった印である。

use blitz_file::絶対ファイルパス;

use crate::distant_view::error::採取の読み取りError;

pub(super) fn try_幅と高さを読む(パス: &絶対ファイルパス) -> Result<(usize, usize), 採取の読み取りError> {
    let 本文 = パス.try_文字列として読む().map_err(|誤り| 採取の読み取りError::ファイルを読めなかった { パス: パス.clone(), 誤り })?;
    let mut 語一覧 = 本文.split_whitespace();
    let (Some(幅の文字列), Some(高さの文字列)) = (語一覧.next(), 語一覧.next()) else {
        return Err(採取の読み取りError::寸法の行に幅と高さが並んでいない {
            パス: パス.clone(), 本文: 本文.clone()
        });
    };
    Ok((try_数として読む(パス, 幅の文字列)?, try_数として読む(パス, 高さの文字列)?))
}

pub(super) fn try_バイト列を読む(パス: &絶対ファイルパス) -> Result<Vec<u8>, 採取の読み取りError> {
    パス.try_読む().map_err(|誤り| 採取の読み取りError::ファイルを読めなかった { パス: パス.clone(), 誤り })
}

fn try_数として読む(パス: &絶対ファイルパス, 文字列: &str) -> Result<usize, 採取の読み取りError> {
    文字列.parse().map_err(|_| 採取の読み取りError::寸法の文字列を数として読めない {
        パス: パス.clone(),
        文字列: 文字列.to_string(),
    })
}
