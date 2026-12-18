//! @explain @contract 版付きエディターチャンクJSONの最新の形と、版の判別から最新への変換の入口。旧版・欠損・不正値を推測で補わない。
//! 版の判別は`version_dispatch`が、読み書きする型は`version5`が、素材のパスの解決は`エディターチャンクソースのファイルdef`が、配置識別子の正準化は`配置識別子def`が、散布の群と個体の形と検査は`scatter`が、地表材質の重みの由来は`地表材質の重みのソースdef`が持つ。

#[path = "source/scatter.rs"]
mod scatter;
#[path = "source/version5.rs"]
mod version5;
#[path = "source/version_dispatch.rs"]
mod version_dispatch;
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

/// @coupled @contract エディターが書き出すチャンクソースの最新の形式版。書き手はeditor_serverの`export/editor_chunk_source.rs`にあり、
/// 両者の版が食い違うと焼きが必ず「形式版に対応していない」で落ちる。一致は`cargo xtask conform`の定数の組が見る。
pub(super) const エディターチャンクソースの現在の形式版: u32 = 5;

pub(crate) struct エディターチャンクソース {
    高さ格子のファイル: 絶対ファイルパス,
    地表材質の重み: 地表材質の重みのソース,
    pub(crate) 散布の群一覧: Vec<散布の群ソース>,
}

impl エディターチャンクソース {
    pub(crate) fn try_ファイルから読む(マニフェスト: &絶対ファイルパス) -> Result<Self, アセットのコンパイルError> {
        let ファイル = エディターチャンクソースのファイル::new(マニフェスト);
        let 本文 = ファイル.try_本文を読む()?;
        Self::try_from形式版を名乗る本文(&ファイル, &本文)
    }

    /// @purpose @explain 版ごとの変換だけが呼ぶ組み立て。検査をここへ集めるため、版の側は欄の構成と変換方法だけを持つ。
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
