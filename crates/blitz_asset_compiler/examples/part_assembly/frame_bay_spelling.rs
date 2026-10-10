//! 骨格方式の部品と、面に属さない接合点の文字列の正本。Blender側が骨格1件と壁3種と切妻屋根と床板へ与えた
//! 名前と、壁の外面へ付ける飾りとして一体型から流用する出窓の名前を、この1箇所だけが持つ。
//! 骨格の側面と2つの口の対応は`frame_bay_face`が持つ。
//!
//! 手順(`frame_recipe`)から分けるのは、文字列が手順の数だけ写ると、Blender側が名前を変えたときに
//! 1つだけ直し忘れる形の食い違いが起きるためである。
//! 参照: `_doc/設計/部品カタログと接合点.md`「段7: 一間四方の骨格へ壁をはめる」

use blitz_assembly::{接合点名, 部品ID};

const 骨格の文字列: &str = "Mod_Frame_Bay_Single";
const 平壁の文字列: &str = "Mod_Wall_HalfTimber_Solid";
const 窓壁の文字列: &str = "Mod_Wall_HalfTimber_Window";
const 扉枠付きの壁の文字列: &str = "Mod_Wall_HalfTimber_DoorFrame";
const 切妻屋根の文字列: &str = "Mod_Frame_Roof_Gable";
const 床板の文字列: &str = "Mod_Frame_Floor";
const 出窓の文字列: &str = "Mod_Tavern_Oriel_F2";

/// はめ口へ入れる壁の種類。壁3種の外枠は同じ位置と姿勢と寸法で宣言されているため、
/// 接合には現れず、違うのはメッシュと材質スロットの数だけである。
#[derive(Debug, Clone, Copy)]
pub(super) enum はめる壁Kind {
    平壁,
    窓壁,
    扉枠付きの壁,
}

impl はめる壁Kind {
    pub(super) fn try_部品id(self) -> Result<部品ID, String> {
        try_calc部品id(match self {
            Self::平壁 => 平壁の文字列,
            Self::窓壁 => 窓壁の文字列,
            Self::扉枠付きの壁 => 扉枠付きの壁の文字列,
        })
    }
}

pub(super) fn try_骨格の部品id() -> Result<部品ID, String> {
    try_calc部品id(骨格の文字列)
}

/// 1ベイぶんの切妻屋根。宣言する接合点は下面積層1件だけであり、骨格の上面へ載ることしかできない。
pub(super) fn try_切妻屋根の部品id() -> Result<部品ID, String> {
    try_calc部品id(切妻屋根の文字列)
}

/// 1ベイぶんの床板。宣言する接合点は床の外枠1件だけであり、骨格の床のはめ口へ収まることしかできない。
pub(super) fn try_床板の部品id() -> Result<部品ID, String> {
    try_calc部品id(床板の文字列)
}

/// 壁の外面へ付ける飾りとして一体型の家から流用する出窓。壁面差込を宣言しており、
/// 壁3種が新しく持った外面の飾り取付と噛み合う。
pub(super) fn try_出窓の部品id() -> Result<部品ID, String> {
    try_calc部品id(出窓の文字列)
}

/// 壁3種が共通で持つ、外面の中心の取付面。骨格のはめ口と向かい合う外枠の裏側にあたる。
pub(super) fn try_壁の外面の飾り取付の接合点名() -> Result<接合点名, String> {
    try_calc接合点名("外面の飾り取付")
}

pub(super) fn try_出窓の壁面差込口の接合点名() -> Result<接合点名, String> {
    try_calc接合点名("壁面差込口")
}

pub(super) fn try_屋根の下面の接合点名() -> Result<接合点名, String> {
    try_calc接合点名("屋根の下面")
}

/// 壁3種が共通で持つ、骨格のはめ口と噛み合う接合点の名前。
pub(super) fn try_壁の外枠の接合点名() -> Result<接合点名, String> {
    try_calc接合点名("壁の外枠")
}

pub(super) fn try_骨格の上面の接合点名() -> Result<接合点名, String> {
    try_calc接合点名("骨格の上面")
}

pub(super) fn try_骨格の下面の接合点名() -> Result<接合点名, String> {
    try_calc接合点名("骨格の下面")
}

/// 骨格が土台の梁の上面へ宣言する、床板を受ける口。
pub(super) fn try_床のはめ口の接合点名() -> Result<接合点名, String> {
    try_calc接合点名("床のはめ口")
}

pub(super) fn try_床の外枠の接合点名() -> Result<接合点名, String> {
    try_calc接合点名("床の外枠")
}

pub(super) fn try_calc接合点名(文字列: &str) -> Result<接合点名, String> {
    接合点名::try_new(文字列).map_err(|誤り| 誤り.to_string())
}

pub(super) fn try_calc部品id(文字列: &str) -> Result<部品ID, String> {
    部品ID::try_new(文字列).map_err(|誤り| 誤り.to_string())
}
