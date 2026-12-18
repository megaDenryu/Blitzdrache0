//! @explain @purpose 高さ格子のファイル1本を表す型。宣言したファイルを1回だけ持ち、揃っているかの確認・内容ハッシュの算出・書き出し・読み込みを
//! 同じファイルの上で行う。
//!
//! チャンク1つにつきこの型を1回だけ作るのは、同じファイルを操作のたびに組み直さないためである。
//! 書き出す側(生成器)と読み込む側(実行時形式のコンパイラ)が同じ型を通ることで、ディレクトリの知識が2箇所へ割れない。

use std::path::PathBuf;

use blitz_file::絶対ファイルパス;

use super::error::アセットの配置Error;
use crate::生成台帳def::{内容ハッシュ, 生成台帳の読み書きError};
use crate::高さ格子のソース形式::{try_高さ格子を読み込む, 高さ格子ファイルのreadError};
use blitz_terrain_bake::高さ格子;

#[repr(transparent)]
pub struct 高さ格子のファイル(絶対ファイルパス);

impl 高さ格子のファイル {
    pub fn from宣言したファイル(ファイル: 絶対ファイルパス) -> Self {
        Self(ファイル)
    }

    pub fn 揃っているか(&self) -> bool {
        self.0.在るか()
    }

    /// @contract 前提: 内容ハッシュはファイルを区切って読むため、標準ライブラリへ渡す生のパスを受け取る。
    pub fn try_calc内容ハッシュ(&self) -> Result<Option<内容ハッシュ>, 生成台帳の読み書きError> {
        内容ハッシュ::try_from存在するファイルの中身(self.0.外部の道具へ渡すパス())
    }

    pub fn try_読み込む(&self) -> Result<高さ格子, 高さ格子ファイルのreadError> {
        try_高さ格子を読み込む(&self.0)
    }

    /// @explain チャンク目録ソースの1行がこのファイルを指すときに書く名前。目録の1行は目録の並ぶディレクトリからの名前でチャンクのソースを指す。
    pub fn 目録の行へ書く名前(&self) -> String {
        self.0.名前の表記()
    }

    /// @explain カタログのソース依存一覧へ載せるためのパスのコピー。カタログの依存一覧は生のパスを持つため、その境界でだけ生値へ戻す。
    pub fn toパス(&self) -> PathBuf {
        self.0.外部の道具へ渡すパス().to_path_buf()
    }

    pub fn try_write高さ格子(&self, バイト列: &[u8]) -> Result<(), アセットの配置Error> {
        self.0.try_一時ファイル経由で書き込む(バイト列).map_err(|エラー| アセットの配置Error::宣言したファイルへ書き出せなかった {
            ファイル: self.0.clone(),
            事由: エラー.to_string(),
        })
    }
}
