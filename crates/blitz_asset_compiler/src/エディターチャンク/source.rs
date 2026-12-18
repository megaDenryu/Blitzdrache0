//! @explain @contract 版付きエディターチャンクJSONの形と、読む入口。対応する形式版は1つであり、違う版・欠損・不正値を推測で補わない。
//! 形式版の確認と素材のパスの解決は`エディターチャンクソースのファイルdef`が、読む型は`version5`が、配置識別子の正準化は`配置識別子def`が、散布の群と個体の形と検査は`scatter`が、地表材質の重みの由来は`地表材質の重みのソースdef`が持つ。

#[path = "source/scatter.rs"]
mod scatter;
#[path = "source/version5.rs"]
mod version5;
#[path = "source/エディターチャンクソースのファイルdef.rs"]
mod エディターチャンクソースのファイルdef;
#[path = "source/地表材質の重みのソースdef.rs"]
mod 地表材質の重みのソースdef;
#[path = "source/配置識別子def.rs"]
mod 配置識別子def;

use std::path::PathBuf;

use blitz_file::絶対ファイルパス;

use self::エディターチャンクソースのファイルdef::エディターチャンクソースのファイル;
use crate::error::アセットのコンパイルError;
use blitz_terrain_bake::地表材質の重み格子;
pub(crate) use scatter::散布の群ソース;
use 地表材質の重みのソースdef::地表材質の重みのソース;

pub(crate) struct エディターチャンクソース {
    高さ格子のファイル: 絶対ファイルパス,
    地表材質の重み: 地表材質の重みのソース,
    pub(crate) 散布の群一覧: Vec<散布の群ソース>,
}

impl エディターチャンクソース {
    pub(crate) fn try_ファイルから読む(マニフェスト: &絶対ファイルパス) -> Result<Self, アセットのコンパイルError> {
        let ファイル = エディターチャンクソースのファイル::new(マニフェスト);
        let 本文 = ファイル.try_本文を読む()?;
        ファイル.check形式版(&本文)?;
        ファイル.try_版の型として解析する::<version5::形式版5のエディターチャンクソース>(&本文)?.try_intoエディターチャンクソース(&ファイル)
    }

    /// @purpose 版の型の変換だけが呼ぶ組み立て。検査をここへ集めるため、版の型は欄の構成と変換方法だけを持つ。
    fn try_組み立てる(
        高さ格子のファイル: 絶対ファイルパス, 地表材質の重み: 地表材質の重みのソース, 散布の群一覧: Vec<散布の群ソース>, ファイル: &エディターチャンクソースのファイル<'_>
    ) -> Result<Self, アセットのコンパイルError> {
        scatter::check散布の群一覧(&散布の群一覧, ファイル)?;
        Ok(Self {
            高さ格子のファイル,
            地表材質の重み,
            散布の群一覧,
        })
    }

    pub(crate) fn 高さ格子のファイル(&self) -> &絶対ファイルパス {
        &self.高さ格子のファイル
    }

    /// @explain 増分の鍵が読む、このチャンクが素材として開くファイルの一覧。カタログの依存一覧は生のパスを持つため、その境界でだけ生値へ戻す。
    pub(crate) fn 素材ファイルのパス一覧(&self) -> Vec<PathBuf> {
        let mut 一覧 = vec![self.高さ格子のファイル.外部の道具へ渡すパス().to_path_buf()];
        一覧.push(self.地表材質の重み.開くファイルのパス());
        一覧
    }

    /// @explain 高さ格子の格子点と1対1に並ぶ重みの格子を得る。
    pub(crate) fn try_地表材質の重み格子を得る(&self, 高さ格子の格子点数: u32) -> Result<地表材質の重み格子, アセットのコンパイルError> {
        self.地表材質の重み.try_重み格子を得る(高さ格子の格子点数)
    }
}
