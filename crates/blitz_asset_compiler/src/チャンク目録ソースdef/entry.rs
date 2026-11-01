//! チャンク目録ソースの1行が表す、チャンク座標とアセットIDとソースファイルの対応。
//! 座標をファイル名から逆算せず行の中に明記させるため、ファイル名規約への暗黙の依存が生まれない。
//! ソースのパスは行の中身が決める表記であり、斜線で区切った相対ファイルパスとして成分ごとに確かめて読む。目録の外へ出る表記は行の不正として拒む。

use blitz_engine::{アセットID, チャンク座標};
use blitz_file::相対ファイルパス;

use crate::error::アセットのコンパイルError;

pub struct チャンク目録ソース項目 {
    チャンク: チャンク座標,
    アセット: アセットID,
    ソース相対パス: 相対ファイルパス,
}

impl チャンク目録ソース項目 {
    /// 目録の1行を書き出すための、座標・アセット・相対パスの対応を作る。
    pub fn new(チャンク: チャンク座標, アセット: アセットID, ソース相対パス: 相対ファイルパス) -> Self {
        Self {
            チャンク, アセット, ソース相対パス
        }
    }

    /// 1行は空白区切りの4欄、x、z、アセットID、目録ファイルの配置先からのソース相対パスである。
    pub(super) fn try_from行(行番号: usize, 行: &str) -> Result<Self, アセットのコンパイルError> {
        let 欄一覧: Vec<&str> = 行.split_whitespace().collect();
        let [x文字列, z文字列, id文字列, パス文字列] = 欄一覧.as_slice() else {
            return Err(calc行不正のerror(行番号, 行));
        };
        let (Ok(x), Ok(z)) = (x文字列.parse::<i32>(), z文字列.parse::<i32>()) else {
            return Err(calc行不正のerror(行番号, 行));
        };
        let Ok(アセット) = アセットID::try_new(id文字列) else {
            return Err(calc行不正のerror(行番号, 行));
        };
        let Ok(ソース相対パス) = 相対ファイルパス::try_from斜線で区切った表記(パス文字列) else {
            return Err(calc行不正のerror(行番号, 行));
        };
        Ok(Self {
            チャンク: チャンク座標::new(x, z),
            アセット,
            ソース相対パス,
        })
    }

    pub fn チャンク(&self) -> チャンク座標 {
        self.チャンク
    }

    pub fn アセット(&self) -> &アセットID {
        &self.アセット
    }

    pub fn ソース相対パス(&self) -> &相対ファイルパス {
        &self.ソース相対パス
    }
}

fn calc行不正のerror(行番号: usize, 行: &str) -> アセットのコンパイルError {
    アセットのコンパイルError::チャンク目録ソース行不正 { 行番号, 内容: 行.to_string() }
}
