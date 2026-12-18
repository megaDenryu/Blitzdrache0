//! @explain @contract 画像仮想リソースの実体台帳。グラフ構築のたびに新規作成し、外部持ち込み画像を
//! 登録する。ハンドルの参照はここでのみ行う（実行器とGPU命令の積み先と宣言済み資源の取り出し口が使う）。

use ash::vk;

use super::aspect::画像アスペクト;
use super::handle::画像ハンドル;

struct 画像エントリ {
    世代: u32,
    画像: vk::Image,
    画像ビュー: Option<vk::ImageView>, // 転送だけに使う画像はビューを持たない
    アスペクト: 画像アスペクト,
    寸法: vk::Extent2D,
}

pub(crate) struct 画像レジストリ {
    エントリ一覧: Vec<画像エントリ>,
}

impl 画像レジストリ {
    pub(crate) fn new() -> Self {
        Self { エントリ一覧: Vec::new() }
    }

    /// @explain @purpose @see 外部持ち込み画像を登録する。グラフは毎フレーム新規作成するため世代は常に0でよい
    /// （世代付きハンドルの型自体は、将来グラフ管理リソースを使い回す際の取り違え防止のため
    /// 用意している。参照: `_doc/設計/レンダーグラフ.md`「仮想リソース」）。
    pub(crate) fn 登録する(&mut self, 画像: vk::Image, 画像ビュー: Option<vk::ImageView>, アスペクト: 画像アスペクト, 寸法: vk::Extent2D) -> 画像ハンドル {
        let 添字 = self.エントリ一覧.len();
        let 添字u32 = u32::try_from(添字).unwrap_or_else(|_| panic!("グラフへの画像登録数がu32に収まらない: {添字}"));
        let 世代 = 0;
        self.エントリ一覧.push(画像エントリ {
            世代, 画像, 画像ビュー, アスペクト, 寸法
        });
        画像ハンドル::new(添字u32, 世代)
    }

    fn ハンドルの指すエントリを参照する(&self, ハンドル: 画像ハンドル) -> &画像エントリ {
        let 添字usize = usize::try_from(ハンドル.添字()).unwrap_or_else(|_| panic!("画像ハンドルの添字がusizeに収まらない"));
        let エントリ = self.エントリ一覧.get(添字usize).unwrap_or_else(|| panic!("グラフに登録されていない画像ハンドルが参照された"));
        if エントリ.世代 != ハンドル.世代() {
            panic!("世代の異なる画像ハンドルが参照された(古いグラフのハンドルの使い回し)");
        }
        エントリ
    }

    pub(crate) fn 画像(&self, ハンドル: 画像ハンドル) -> vk::Image {
        self.ハンドルの指すエントリを参照する(ハンドル).画像
    }

    /// @contract 描画の添付に束ねる画像のビュー。ビューを持たない画像を添付に宣言したパスはグラフの組み立ての誤りであり、panicする。
    pub(crate) fn ビュー(&self, ハンドル: 画像ハンドル) -> vk::ImageView {
        self.ハンドルの指すエントリを参照する(ハンドル).画像ビュー.unwrap_or_else(|| panic!("ビューを持たない画像(転送だけに使う画像)を描画の添付に宣言した"))
    }

    pub(crate) fn アスペクト(&self, ハンドル: 画像ハンドル) -> 画像アスペクト {
        self.ハンドルの指すエントリを参照する(ハンドル).アスペクト
    }

    pub(crate) fn 寸法(&self, ハンドル: 画像ハンドル) -> vk::Extent2D {
        self.ハンドルの指すエントリを参照する(ハンドル).寸法
    }
}
