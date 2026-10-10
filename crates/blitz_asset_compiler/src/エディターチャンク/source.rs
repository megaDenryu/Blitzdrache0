//! 版付きエディターチャンクJSONの最新の形と、版の判別から最新への変換の入口。旧版・欠損・不正値を推測で補わない。
//! 版の判別は`version_dispatch`が、版ごとの型と最新への変換は`version1`から`version4`が、格子の解決は`grid_resolution`が、素材のパスの解決は`manifest_file`が、建物配置の形と検証は`placement`が、配置識別子の正準化は`placement_identifier`が、散布の群と個体の形と検証は`scatter`が、地表材質の重みの由来は`weight_source`が持つ。

#[path = "source/格子のソースを解く.rs"]
mod 格子のソースを解く;
#[path = "source/エディターチャンクソースのファイルdef.rs"]
mod エディターチャンクソースのファイルdef;
#[path = "source/placement.rs"]
mod placement;
#[path = "source/配置識別子def.rs"]
mod 配置識別子def;
#[cfg(test)]
#[path = "source/建物配置tests.rs"]
mod 建物配置tests;
#[path = "source/scatter.rs"]
mod scatter;
#[cfg(test)]
#[path = "source/散布tests.rs"]
mod 散布tests;
#[path = "source/version1.rs"]
mod version1;
#[path = "source/version2.rs"]
mod version2;
#[path = "source/version3.rs"]
mod version3;
#[path = "source/version4.rs"]
mod version4;
#[path = "source/version_dispatch.rs"]
mod version_dispatch;
#[cfg(test)]
#[path = "source/版の判別tests.rs"]
mod 版の判別tests;
#[path = "source/地表材質の重みのソースdef.rs"]
mod 地表材質の重みのソースdef;

use std::path::PathBuf;

use blitz_file::絶対ファイルパス;

use self::エディターチャンクソースのファイルdef::エディターチャンクソースのファイル;
use crate::建物の格子のソース::{建物の格子ソース, 格子由来の建物定義};
use crate::error::アセットのコンパイルError;
use crate::実行時形式へのコンパイル::建物定義ID;
use blitz_terrain_bake::地表材質の重み格子;
pub(crate) use placement::建物配置ソース;
pub(crate) use scatter::散布の群ソース;
pub(crate) use 地表材質の重みのソースdef::地表材質の重みのソース;

/// エディターが書き出すチャンクソースの最新の形式版。書き手はeditor_serverの`export/editor_chunk_source.rs`にあり、
/// 両者の版が食い違うと焼きが必ず「形式版に対応していない」で落ちる。一致は`cargo xtask conform`の定数の組が見る。
pub(super) const エディターチャンクソースの現在の形式版: u32 = 4;

pub(crate) struct エディターチャンクソース {
    高さ格子のファイル: 絶対ファイルパス,
    地表材質の重み: 地表材質の重みのソース,
    pub(crate) 建物配置一覧: Vec<建物配置ソース>,
    pub(crate) 建物の格子一覧: Vec<格子由来の建物定義>,
    pub(crate) 散布の群一覧: Vec<散布の群ソース>,
}

impl エディターチャンクソース {
    pub(crate) fn try_ファイルから読む(マニフェスト: &絶対ファイルパス) -> Result<Self, アセットのコンパイルError> {
        let ファイル = エディターチャンクソースのファイル::new(マニフェスト);
        let 本文 = ファイル.try_本文を読む()?;
        version_dispatch::try_版を判別して最新の形へ変換する(&ファイル, &本文)
    }

    /// 版ごとの変換だけが呼ぶ組み立て。検証をここへ集めるため、版の側は欄の並びと写し方だけを持つ。
    fn try_組み立てる(
        高さ格子のファイル: 絶対ファイルパス,
        地表材質の重み: 地表材質の重みのソース,
        建物配置一覧: Vec<建物配置ソース>,
        建物の格子ソース一覧: Vec<建物の格子ソース>,
        散布の群一覧: Vec<散布の群ソース>,
        ファイル: &エディターチャンクソースのファイル<'_>,
    ) -> Result<Self, アセットのコンパイルError> {
        placement::check建物配置一覧(&建物配置一覧, ファイル)?;
        scatter::check散布の群一覧(&散布の群一覧, ファイル)?;
        let 建物の格子一覧 = 格子のソースを解く::try_格子のソース一覧を解く(&建物の格子ソース一覧, ファイル)?;
        Ok(Self {
            高さ格子のファイル,
            地表材質の重み,
            建物配置一覧,
            建物の格子一覧,
            散布の群一覧,
        })
    }

    /// 名指した建物定義IDの格子。持っていなければ宣言の規則から組む建物である。
    pub(crate) fn 建物の格子を引く(&self, 識別子: &建物定義ID) -> Option<&格子由来の建物定義> {
        self.建物の格子一覧.iter().find(|定義| 定義.識別子() == 識別子)
    }

    pub(crate) fn 高さ格子のファイル(&self) -> &絶対ファイルパス {
        &self.高さ格子のファイル
    }

    /// 増分の鍵が読む、このチャンクが素材として開くファイルの一覧。カタログの依存一覧は生のパスを持つため、その境界でだけ生値へ戻す。
    pub(crate) fn 素材ファイルのパス一覧(&self) -> Vec<PathBuf> {
        let mut 一覧 = vec![self.高さ格子のファイル.外部の道具へ渡すパス().to_path_buf()];
        一覧.extend(self.地表材質の重み.開くファイルのパス());
        一覧
    }

    /// 高さ格子の格子点と1対1に並ぶ重みの格子を得る。
    pub(crate) fn try_地表材質の重み格子を得る(&self, 高さ格子の格子点数: u32) -> Result<地表材質の重み格子, アセットのコンパイルError> {
        self.地表材質の重み.try_重み格子を得る(高さ格子の格子点数)
    }
}
