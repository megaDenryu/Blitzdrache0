//! @explain @purpose @contract @rejected 明るさの圧縮を通す前の高ダイナミックレンジの1画素と、その画素の相対輝度。どちらもGPUから読み戻した値そのものを表す。
//!
//! 値域の検査を持たないのは、この層の入口が受け取るのが読み戻した生の観測であり、負や非有限を含みうるためである。
//! ここで弾くと、ヒストグラムを作る前に画素を捨てる判断をすることになる。3つの枠(ビン・零以下・非有限)の
//! どれへ入るかを決めるのは`輝度の区分`であり、そこまで値を落とさずに運ぶ。
//!
//! それでも生の単精度で受け取らないのは、この層に明るさの目盛が3つあるためである。線形の輝度・対数輝度・
//! 補正段はどれも単精度1つで表され、取り違えても署名が通る。型を分けることで、対数の目盛の値を
//! 線形の境界と比べる呼び出しを書けなくする。

/// @explain 明るさの圧縮を通す前の高ダイナミックレンジの1画素。成分の並びは赤・緑・青である。
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 明るさの圧縮前のHDR画素([f32; 3]);

impl 明るさの圧縮前のHDR画素 {
    pub fn new(赤: f32, 緑: f32, 青: f32) -> Self {
        Self([赤, 緑, 青])
    }

    /// @explain 読み戻した成分の並びから作る。並びは赤・緑・青である。
    pub fn from成分(成分: [f32; 3]) -> Self {
        Self(成分)
    }

    pub(super) fn 成分(self) -> [f32; 3] {
        self.0
    }
}

/// @explain @contract 明るさの圧縮を通す前の高ダイナミックレンジの相対輝度。線形の目盛の値であり、負も非有限も取りうる。
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct 明るさの圧縮前の相対輝度(f32);

impl 明るさの圧縮前の相対輝度 {
    pub fn new(値: f32) -> Self {
        Self(値)
    }

    /// @contract 線形の境界値との比較と、正の相対輝度への絞り込みだけがこの入口を使う。
    pub fn 値(self) -> f32 {
        self.0
    }
}

/// @explain @contract 明るさの圧縮を通す前の高ダイナミックレンジの画素の覆いの割合。高ダイナミックレンジへ書く色のパスがアルファへ書く値であり、不透明な物が覆う画素は1、どの色のパスも書かず消去のままの画素は0である。
/// 色の成分と同じく、読み戻した生の観測であるため値域を検査しない。
#[repr(transparent)]
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct 明るさの圧縮前の覆いの割合(f32);

impl 明るさの圧縮前の覆いの割合 {
    pub fn new(値: f32) -> Self {
        Self(値)
    }

    /// @explain @contract 自動露出がこの画素を数えるか。覆いの割合が下限より大きい画素だけを数える。比較が偽になる NaN は数えない。
    pub(super) fn 数えるか(self) -> bool {
        self.0 > 集計対象の覆いの割合の下限
    }
}

/// @explain @contract @coupled 自動露出が数える画素の覆いの割合の下限。この値ちょうどの画素(背景の色が見える画素)は数えない。slang の写し `shaders/auto_exposure_histogram.slang` の `countedCoverageLowerBound` と同じ値でなければならない(`cargo xtask conform` が見る)。
pub(super) const 集計対象の覆いの割合の下限: f32 = 0.0;

/// @explain 覆いの割合を持つ、明るさの圧縮を通す前の高ダイナミックレンジの1画素。読み戻したアルファまで含めた画素であり、自動露出が数えるかを覆いの割合で決める。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 覆いの割合を持つHDR画素 {
    色: 明るさの圧縮前のHDR画素,
    覆いの割合: 明るさの圧縮前の覆いの割合,
}

impl 覆いの割合を持つHDR画素 {
    pub fn new(色: 明るさの圧縮前のHDR画素, 覆いの割合: 明るさの圧縮前の覆いの割合) -> Self {
        Self { 色, 覆いの割合 }
    }

    /// @explain 読み戻した成分の並びから作る。並びは赤・緑・青・アルファである。
    pub fn from成分([赤, 緑, 青, アルファ]: [f32; 4]) -> Self {
        Self::new(明るさの圧縮前のHDR画素::new(赤, 緑, 青), 明るさの圧縮前の覆いの割合::new(アルファ))
    }

    pub(super) fn 数えるか(self) -> bool {
        self.覆いの割合.数えるか()
    }

    pub(super) fn 色(self) -> 明るさの圧縮前のHDR画素 {
        self.色
    }
}
