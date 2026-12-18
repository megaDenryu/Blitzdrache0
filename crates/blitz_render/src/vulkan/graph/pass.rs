//! @explain @see パス宣言: 読み/書きするリソースと種別、実際にGPU命令をコマンドバッファへ積むクロージャ。
//! 参照: `_doc/設計/レンダーグラフ.md`「パス」。

use super::context::GPU命令の積み先と宣言済み資源の取り出し口;
use super::depth_attachment::深度アタッチメント;
use super::handle::画像ハンドル;
use super::usage::画像用途;
use super::カラー添付列def::カラー添付列;
use super::クリア指定def::クリア指定;
use super::バッファ用途列::バッファ用途列;

/// @explain @contract グラフィックス/コンピュート/転送のパス種別。begin/end renderingの要否と
/// アタッチメント構成をここから実行器が導く（クロージャはバインド+ドローだけを書く）。
///
/// 注意: グラフィックスのカラー・深度は判断35でともに省略可へ拡張した
/// （シャドウパスは深度のみを持つ）。カラーが1枚も無く深度も無いのはパス宣言の誤りであり、
/// `パス宣言::new`がpanicで検出する。
pub(crate) enum パス種別 {
    グラフィックス {
        カラー: カラー添付列,
        深度: Option<深度アタッチメント>,
        クリア指定: クリア指定,
    },
    コンピュート,
    転送,
}

pub(crate) struct パス宣言<'a> {
    pub(crate) 名前: &'static str,
    pub(crate) 読み画像: Vec<(画像ハンドル, 画像用途)>,
    pub(crate) 書き画像: Vec<(画像ハンドル, 画像用途)>,
    pub(crate) 読みバッファ: バッファ用途列,
    pub(crate) 書きバッファ: バッファ用途列,
    pub(crate) 種別: パス種別,
    pub(crate) gpu命令をコマンドバッファへ積む: Box<dyn FnOnce(&GPU命令の積み先と宣言済み資源の取り出し口) + 'a>,
}

impl<'a> パス宣言<'a> {
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn new(
        名前: &'static str,
        読み画像: Vec<(画像ハンドル, 画像用途)>,
        書き画像: Vec<(画像ハンドル, 画像用途)>,
        読みバッファ: impl Into<バッファ用途列>,
        書きバッファ: impl Into<バッファ用途列>,
        種別: パス種別,
        gpu命令をコマンドバッファへ積む: impl FnOnce(&GPU命令の積み先と宣言済み資源の取り出し口) + 'a,
    ) -> Self {
        if matches!(&種別, パス種別::グラフィックス { カラー, 深度: None, .. } if カラー.一枚も無いか()) {
            panic!("パス「{名前}」のグラフィックス種別がカラー・深度のどちらも持たない(パス宣言の誤り)");
        }
        Self {
            名前,
            読み画像,
            書き画像,
            読みバッファ: 読みバッファ.into(),
            書きバッファ: 書きバッファ.into(),
            種別,
            gpu命令をコマンドバッファへ積む: Box::new(gpu命令をコマンドバッファへ積む),
        }
    }
}
