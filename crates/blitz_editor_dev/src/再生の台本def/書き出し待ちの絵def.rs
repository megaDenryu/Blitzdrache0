//! @explain @purpose 書き出し待ちの絵: 台本の「ゲームビューの絵を書き出す」行と「シーンビューの絵を書き出す」行のうち、次の該当する描画で提示画像を読み戻して PNG を書くのを待っている行と書き出し先。
//! 行に達した描画を終えたときには、その描画の絵はもう読み戻せない。そのため次の描画まで待たせ、その描画で読み戻しを求め、読み戻した提示画像からメインのウインドウの対象の欄の矩形を切り抜いて書き出す。
//! 描画ごとに書き換えるため、設計解釈マーカーを付けない。

use blitz_editor::起動の入口::この描画の描き方;
use blitz_editor_core::絶対ファイルパス;
use blitz_render::{シーンを描く矩形, 読み戻し画像};
use image::codecs::png::PngEncoder;
use image::{ExtendedColorType, ImageEncoder};

use super::台本の絵のwrite_error::台本の絵のwriteError;
use super::台本の行def::台本の行;

/// @explain 読み戻し画像の1画素のバイト数(RGBA8)。
const 画素のバイト数: usize = 4;

/// @explain @purpose 絵を書き出す欄とは、書き出す絵が、再生中のゲームビューの欄か、再生していないときのシーンビューの欄かの区別のことである。欄を描いていないときの失敗の理由が欄ごとに違う。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum 絵を書き出す欄 {
    ゲームビュー,
    シーンビュー,
}

impl 絵を書き出す欄 {
    pub(super) fn 書き出し失敗の見出し(self) -> &'static str {
        match self {
            Self::ゲームビュー => "ゲームビューの絵を書き出せなかった",
            Self::シーンビュー => "シーンビューの絵を書き出せなかった",
        }
    }
}

/// @explain @contract 書き出し待ちの絵とは、次の描画で読み戻した絵を書き出す、台本の行と書き出し先の組のListのことである。絵を書き出す欄は1つに決まっている。
pub(super) struct 書き出し待ちの絵 {
    欄: 絵を書き出す欄,
    待っている行list: Vec<(台本の行, 絶対ファイルパス)>,
}

impl 書き出し待ちの絵 {
    /// @explain 何も待っていない値。
    pub(super) fn from欄(欄: 絵を書き出す欄) -> Self {
        Self { 欄, 待っている行list: Vec::new() }
    }

    /// @explain 行と書き出し先を、次の再生中の描画まで待たせる。
    pub(super) fn 待たせる(&mut self, 行: 台本の行, 先: 絶対ファイルパス) {
        self.待っている行list.push((行, 先));
    }

    /// @explain 再生中の描画の描き方。待っている行があれば、提示画像も読み戻す。
    pub(super) fn この描画の描き方(&self) -> この描画の描き方 {
        if self.待っている行list.is_empty() {
            この描画の描き方::描くだけ
        } else {
            この描画の描き方::描いて提示画像を読み戻す
        }
    }

    /// @explain 読み戻した提示画像と欄の矩形から、待っている全部の行の絵を書き出し、行ごとの結果を返す。待つ行は空になる。
    pub(super) fn write待ちの絵(&mut self, 画像: Option<&読み戻し画像>, 矩形: Option<シーンを描く矩形>) -> Vec<(台本の行, Result<(), 台本の絵のwriteError>)> {
        let 欄 = self.欄;
        std::mem::take(&mut self.待っている行list)
            .into_iter()
            .map(|(行, 先)| {
                let 結果 = try_write絵(画像, 矩形, &先, 欄);
                (行, 結果)
            })
            .collect()
    }

    /// @explain 書き出せないまま待っていた行を全部取り出す。待つ行は空になる。
    pub(super) fn take待ちの行list(&mut self) -> Vec<台本の行> {
        std::mem::take(&mut self.待っている行list).into_iter().map(|(行, _)| 行).collect()
    }
}

// @explain 読み戻した提示画像から、欄の矩形を切り抜いて PNG に符号化し、書き出し先へ一時ファイル経由で書く。
fn try_write絵(画像: Option<&読み戻し画像>, 矩形: Option<シーンを描く矩形>, 先: &絶対ファイルパス, 欄: 絵を書き出す欄) -> Result<(), 台本の絵のwriteError> {
    let 画像 = 画像.ok_or(台本の絵のwriteError::読み戻せなかった)?;
    let 矩形 = 矩形.ok_or(match 欄 {
        絵を書き出す欄::ゲームビュー => 台本の絵のwriteError::ゲームビューを描いていない,
        絵を書き出す欄::シーンビュー => 台本の絵のwriteError::シーンビューを描いていない,
    })?;
    let 切り抜いた画素 = try_矩形の画素を切り抜く(画像, 矩形)?;
    let mut png = Vec::new();
    PngEncoder::new(&mut png)
        .write_image(&切り抜いた画素, 矩形.寸法().幅(), 矩形.寸法().高さ(), ExtendedColorType::Rgba8)
        .map_err(台本の絵のwriteError::PNGに符号化できない)?;
    先.try_一時ファイル経由で書き込む(&png).map_err(|理由| 台本の絵のwriteError::ファイルを書けない { パス: 先.clone(), 理由 })
}

// @explain 読み戻した提示画像の RGBA8 のバイト列から、矩形の画素を上の行から順に並べたバイト列を作る。矩形が画像に収まらなければ理由を返す。
fn try_矩形の画素を切り抜く(画像: &読み戻し画像, 矩形: シーンを描く矩形) -> Result<Vec<u8>, 台本の絵のwriteError> {
    if !矩形.提示画像に収まるか(画像.提示の寸法()) {
        return Err(台本の絵のwriteError::矩形が画像に収まらない);
    }
    let 番号 = |値: u32| usize::try_from(値).map_err(|_| 台本の絵のwriteError::矩形が画像に収まらない);
    let (画像の幅, 左, 上) = (番号(画像.幅())?, 番号(矩形.原点().横())?, 番号(矩形.原点().縦())?);
    let (幅, 高さ) = (番号(矩形.寸法().幅())?, 番号(矩形.寸法().高さ())?);
    let mut 切り抜いた画素 = Vec::with_capacity(幅 * 高さ * 画素のバイト数);
    for 縦 in 上..上 + 高さ {
        let 始まり = (縦 * 画像の幅 + 左) * 画素のバイト数;
        let 行の画素 = 画像.rgba8のバイト列().get(始まり..始まり + 幅 * 画素のバイト数).ok_or(台本の絵のwriteError::矩形が画像に収まらない)?;
        切り抜いた画素.extend_from_slice(行の画素);
    }
    Ok(切り抜いた画素)
}
