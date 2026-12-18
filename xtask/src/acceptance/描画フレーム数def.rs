//! @explain @purpose @contract 描画フレーム数: 1回の起動で描き切る枚数。読み戻すのは最後の1枚であり、それまでの枚数が
//! ストリーミングと時間再構成を落ち着かせる。
//!
//! 裸の数で配らないのは、0枚が「読み戻す最後の1枚が存在しない指定」であり、その破れが書き出しの無いまま
//! 読み戻しへ進んで「ファイルが無い」という遠い失敗に化けるためである。

#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 描画フレーム数(u32);

impl 描画フレーム数 {
    /// @contract 注意: 枚数は原文のリテラルであるため、0枚の破れは書き誤りであり、定数として使う限りコンパイル時に落ちる。
    pub const fn new(枚数: u32) -> Self {
        assert!(枚数 > 0, "描画フレーム数が0である");
        Self(枚数)
    }

    /// @explain 枚数そのもの。報告の文面へ数として埋める入口が読む。
    pub const fn 枚数(self) -> u32 {
        self.0
    }

    /// @explain アプリの`--frames`へ渡す文字列。生の文字列へ戻るのはここだけである。
    pub(super) fn 文字列(self) -> String {
        self.0.to_string()
    }
}
