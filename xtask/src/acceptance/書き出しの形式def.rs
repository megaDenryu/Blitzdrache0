//! @explain @purpose 書き出しの形式: 最終フレームをどの形式で書き出させるか。明るさの圧縮とsRGB符号化を通した提示画像と、
//! 通す前の単精度である。
//!
//! 真偽値で持たないのは、真がどちらを指すかが呼び出し側の記憶になるためである。
//! アプリへ渡す選択肢の文字列を知るのはこの型だけであり、書き出しを求める入口はどれも選択肢の名前で指定する。

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum 書き出しの形式 {
    提示画像,       // 明るさの圧縮とsRGB符号化を通したRGBA8。絵の目視と画素の判定がこれを読む
    明るさの圧縮前, // 明るさの圧縮を通す前の単精度。項ごとの比や輝度の分布を測る判定がこれを読む
    最終深度,       // 深度プリパスが書いた最終深度。深度の同値性を見る判定がこれを読む
}

impl 書き出しの形式 {
    /// @explain 全部の形式。汎用の口が同じ文字列を積むことを拒む判定と、書き出したファイルの後始末が読む。
    pub(super) const 全形式: [Self; 3] = [Self::提示画像, Self::明るさの圧縮前, Self::最終深度];

    pub(super) fn 選択肢の文字列一覧() -> Vec<&'static str> {
        Self::全形式.into_iter().map(Self::選択肢の文字列).collect()
    }

    pub(super) fn 選択肢の文字列(self) -> &'static str {
        match self {
            Self::提示画像 => "--dump-frame",
            Self::明るさの圧縮前 => "--dump-hdr-frame",
            Self::最終深度 => "--dump-depth-frame",
        }
    }

    /// @explain その形式で書き出されたファイルの拡張子。文字列を知るのはこの型だけである。
    pub(super) fn 拡張子(self) -> blitz_file::拡張子 {
        match self {
            Self::提示画像 => blitz_file::拡張子::new("raw"),
            Self::明るさの圧縮前 => blitz_file::拡張子::new("hdr32"),
            Self::最終深度 => blitz_file::拡張子::new("depth32"),
        }
    }
}
