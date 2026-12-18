//! @external @coupled @explain 表を置いた後のパネルの空き: 頁の表を置いた後に、パネルの中で表の右と下に空いている幅と高さ。書き出しは、これで頁が途中で切れずに収まったかを判定する。
//! 測るのは、カタログの画面が表の右と下に置く部品である(`カタログの画面def/パネルの空きの書き込み先def.rs`)。egui は、はみ出した表に合わせて配置先の領域を広げ、使える大きさを0で止めるため、はみ出した向きの空きは0になる。
//! 表の端とパネルの端の間が部品の間隔より狭いときも0になり、はみ出したと判定する。途中で見切れた絵を書き出さない側へ倒すためである。
//! 判定の答えの列挙(頁の収まり・はみ出した向き)は、この型の操作が返す値であり、この型と一緒に読むため同じファイルに置く。

use std::fmt;

use blitz_design::{MValueObject, M不変Data};
use sengen_egui::{縦横の論理画素, 論理画素};

/// @explain 表を置いた後のパネルの空きとは、頁の表を置いた後に、パネルの中で表の右に空いている幅と、表の下に空いている高さの組のことである。はみ出した向きの空きは0である。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct 表を置いた後のパネルの空き {
    空き: 縦横の論理画素, // 横は表の右に空いている幅、縦は表の下に空いている高さ
}
impl M不変Data for 表を置いた後のパネルの空き {}
impl MValueObject for 表を置いた後のパネルの空き {}

impl 表を置いた後のパネルの空き {
    pub(crate) const fn from右と下の空き(空き: 縦横の論理画素) -> Self {
        Self { 空き }
    }

    /// @explain @external @coupled 頁の表が、右と下のどちらにも空きを持って収まったか、どの向きにはみ出したかを判定する。
    /// 注意: はみ出した向きの空きが0になるのは egui 0.32 の配置の振る舞いであり、SengenEgui の約束ではない。egui か SengenEgui のバージョンを上げたら、書き出しのログではみ出しの判定が出ることを確認し直す。
    pub(crate) fn 収まりを判定する(self) -> 頁の収まり {
        let 右が空いているか = self.空き.横 > 論理画素::ゼロ;
        let 下が空いているか = self.空き.縦 > 論理画素::ゼロ;
        match (右が空いているか, 下が空いているか) {
            (true, true) => 頁の収まり::収まった,
            (false, true) => 頁の収まり::はみ出した(はみ出した向き::右),
            (true, false) => 頁の収まり::はみ出した(はみ出した向き::下),
            (false, false) => 頁の収まり::はみ出した(はみ出した向き::右と下),
        }
    }
}

// @explain 表の右と下の空きを論理画素の数で書く。書き出しが、頁ごとに標準出力へ出す。
impl fmt::Display for 表を置いた後のパネルの空き {
    fn fmt(&self, フォーマッタ: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(フォーマッタ, "表の右の空き {}、下の空き {}(論理画素)", self.空き.横.倍精度の小数にする(), self.空き.縦.倍精度の小数にする())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum 頁の収まり {
    収まった,
    はみ出した(はみ出した向き),
}
impl M不変Data for 頁の収まり {}
impl MValueObject for 頁の収まり {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum はみ出した向き {
    右,
    下,
    右と下,
}
impl M不変Data for はみ出した向き {}
impl MValueObject for はみ出した向き {}

// @explain はみ出した向きを、失敗の文と標準出力の文に入れる語で書く。
impl fmt::Display for はみ出した向き {
    fn fmt(&self, フォーマッタ: &mut fmt::Formatter<'_>) -> fmt::Result {
        let 向きの語 = match self {
            Self::右 => "右",
            Self::下 => "下",
            Self::右と下 => "右と下",
        };
        フォーマッタ.write_str(向きの語)
    }
}
