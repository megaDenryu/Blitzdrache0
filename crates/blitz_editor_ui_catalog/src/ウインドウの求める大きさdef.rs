//! ウインドウの求める大きさ: カタログのウインドウを開くときに OS へ求める内側の大きさと、求めた大きさを実際の大きさと並べて標準出力へ出すこと。
//! 書き出しのときは決まった大きさを求める。OS が画面に合わせて大きさを抑えるか・拡大率がいくつかは、開くまで分からないため、書き出した絵ごとに、求めた大きさと実際の内側の大きさと拡大率と egui が使った領域を1行ずつ出す。大佐が頁の分け方を決める材料である。
//! 参照: `_doc/設計/カタログの書き出しと測る条件と並びの実装の設計.md` の判断1。

use std::fmt;

use blitz_design::{MValueObject, M不変Data};
use winit::dpi::LogicalSize;
use winit::window::{Window, WindowAttributes};

/// 書き出しのときに求める内側の大きさ(論理の画素)。よく使われる画面の大きさであり、表が切れるかを読むための最初の値である。
const 書き出しのときの大きさ: LogicalSize<u32> = LogicalSize { width: 1920, height: 1080 };

/// ウインドウの求める大きさとは、カタログのウインドウを開くときに、内側の大きさを OS に任せるか、決まった論理の大きさを求めるかの区別のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ウインドウの求める大きさ {
    /// 内側の大きさを OS に任せる(人が見るふだんの起動)。
    OSに任せる,
    /// 決まった論理の大きさを求める(書き出し)。
    論理の大きさ(LogicalSize<u32>),
}

impl M不変Data for ウインドウの求める大きさ {}
impl MValueObject for ウインドウの求める大きさ {}

impl ウインドウの求める大きさ {
    /// 書き出しのときに求める大きさ。
    pub(crate) const fn 書き出しのとき() -> Self {
        Self::論理の大きさ(書き出しのときの大きさ)
    }

    /// ウインドウの属性へ、求める内側の大きさを足す。OS に任せるときは属性を変えない。
    pub(crate) fn with属性へ足す(self, 属性: WindowAttributes) -> WindowAttributes {
        match self {
            Self::OSに任せる => 属性,
            Self::論理の大きさ(大きさ) => 属性.with_inner_size(大きさ),
        }
    }

    /// 書き出した絵ごとに、求めた大きさ・実際の内側の大きさ・拡大率・egui が使った領域を、絵の名前を添えて1行ずつ標準出力へ出す。
    /// egui が使った領域は、パネルとウインドウが使った領域であり、スクロールの中で隠れた表の中身の大きさは含まない。
    pub(crate) fn print実際の大きさと並べて(self, 絵の名前: &impl fmt::Display, ウインドウ: &Window, eguiの本体: &egui::Context) {
        let 内側 = ウインドウ.inner_size();
        let 使った領域 = eguiの本体.used_rect();
        println!("[ui-catalog] {絵の名前}: 求めたウインドウの内側の大きさ(論理の画素) {self}");
        println!("[ui-catalog] {絵の名前}: 実際の内側の大きさ(物理の画素) {}x{}", 内側.width, 内側.height);
        println!("[ui-catalog] {絵の名前}: 拡大率 {}", ウインドウ.scale_factor());
        println!("[ui-catalog] {絵の名前}: egui が使った領域(論理の画素) {}x{}(左上 {},{})", 使った領域.width(), 使った領域.height(), 使った領域.min.x, 使った領域.min.y);
    }
}

impl fmt::Display for ウインドウの求める大きさ {
    fn fmt(&self, フォーマッタ: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OSに任せる => write!(フォーマッタ, "OS に任せた"),
            Self::論理の大きさ(大きさ) => write!(フォーマッタ, "{}x{}", 大きさ.width, 大きさ.height),
        }
    }
}
