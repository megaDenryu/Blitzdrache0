//! 開発用UI描画データ(公開API)から、このフレームぶんのジオメトリ書き込みと`vulkan::frame::UI描画入力`の組み立てを行う(判断33・34)。
//! あわせて、待っているUIテクスチャの部分の書き換えをこのスロットの書き込み元へ写し、UIの描画パスより前に積む転送として入力へ載せる。
//! UIのパスを積まないフレーム(描く有効なメッシュが無いフレーム)は書き換えを写さずに待たせる。写した転送を積まずに捨てると書き換えが失われるためである。
//! メッシュ結合・シザー変換は`merge`に委ねる。

mod merge;

use super::レンダラー;
use crate::error::レンダラーError;
use crate::ui_draw_data::UI描画データ;
use crate::vulkan;
use crate::vulkan::sync::フレームスロット添字;

impl レンダラー {
    /// `データ`が`None`、または有効なメッシュ(頂点・インデックスとも非空)が1つも無ければ`None`を返し、UIパス自体をグラフへ積ませない。
    /// 前提: このスロットの描画完了フェンスは待機済みであり、`Some`を返したフレームは必ずUIのパスを積む。
    pub(super) fn try_ui描画入力を組み立てる(&mut self, フレーム添字: フレームスロット添字, データ: Option<&UI描画データ>) -> Result<Option<vulkan::frame::UI描画入力>, レンダラーError> {
        let Some(データ) = データ else { return Ok(None) };
        let mut 有効一覧 = データ.メッシュ一覧.iter().filter(|メッシュ| merge::有効なメッシュか(メッシュ)).peekable();
        if 有効一覧.peek().is_none() {
            return Ok(None);
        }

        let 寸法 = self.提示.寸法().to_vulkanの範囲();
        let (頂点一覧結合, インデックス一覧結合, 項目一覧) = self.メッシュ列を結合する(有効一覧, 寸法);

        let 確保係 = self.環境.資源の確保係を貸す();
        let (頂点バッファ, インデックスバッファ) = self.ui一式.try_ジオメトリを書き込む(&確保係, フレーム添字, &頂点一覧結合, &インデックス一覧結合)?;
        let 部分の転送 = self.ui一式.try_待っている書き換えをスロットへ写す(self.環境.device(), フレーム添字)?;

        Ok(Some(vulkan::frame::UI描画入力 {
            pipeline: self.ui一式.pipeline_handle(),
            layout: self.ui一式.pipeline_layout(),
            頂点バッファ,
            インデックスバッファ,
            項目一覧,
            部分の転送,
        }))
    }
}
