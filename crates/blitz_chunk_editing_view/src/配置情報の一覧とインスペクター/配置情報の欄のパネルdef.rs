//! 配置情報の欄のパネル: インスペクターの先頭へ出す、選んでいる配置情報の欄のListと、数の欄をドラッグしている間の確定前の欄の変更を持ち、その項目の木を組む。
//! 欄の部品は層4(`確定前の欄の変更`)が描き、このパネルは発した操作を `チャンク編集のパネルの変更` へ写す。操作には、欄を描いた時点の欄のList(`Arc` で共有し、作ったときの選択を持つ)を添える。確定と一覧の行の選択が同じフレームに来ても、欄を描いた物へ確定するためである。
//! 欄のListは、パネルの選択でなく、欄のListを作ったときの選択の物の欄として描く。層6は選択が替わったときに、UIを実行した後で欄のListを作り直すため、選択を替えたクリックを受けるUIの実行は前の物の欄を描き、打ちかけの文字の欄を前の物へ確定させる。
//! 確定前の値は、欄のListの対象が替わったときに捨てる。別の物の欄に、前の物のドラッグの値を出さないためである。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「配置情報の約束」の「インスペクター」の1・3・5。

use std::sync::Arc;

use blitz_chunk_editing_core::配置情報の欄;
use blitz_design::{MValueObject, M不変Data};
use blitz_editor_view::{インスペクターの項目を組む, 欄の操作, 確定前の欄の変更};
use sengen_egui::ノード;

use super::{配置情報のパネルの変更, 配置情報の欄List};
use crate::チャンク編集のパネルの変更;

/// 配置情報の欄のパネルとは、インスペクターに出す選んでいる配置情報の欄のListと、数の欄をドラッグしている間の確定前の欄の変更の組のことである。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct 配置情報の欄のパネル {
    欄list: Arc<配置情報の欄List>, // 層6が、ファイルか選択が変わったときに作り直して渡す。複製のたびに欄を写さないよう共有する
    確定前: 確定前の欄の変更<配置情報の欄>,
}

impl M不変Data for 配置情報の欄のパネル {}
impl MValueObject for 配置情報の欄のパネル {}

impl 配置情報の欄のパネル {
    /// 層6が渡した欄のList。
    pub fn 欄list(&self) -> &配置情報の欄List {
        &self.欄list
    }

    /// 欄のListを、層6が作り直した並びへ替えた値。対象が替わったなら確定前の値を捨て、同じ物なら残す。
    #[must_use]
    pub fn with欄list(&self, 欄list: Arc<配置情報の欄List>) -> Self {
        let 確定前 = if 欄list.対象() == self.欄list.対象() { self.確定前.clone() } else { 確定前の欄の変更::default() };
        Self { 欄list, 確定前 }
    }

    /// 欄の部品が発した操作を受けた値。動かした値を確定前の値として持ち、確定したら捨てる。
    #[must_use]
    pub fn apply欄の操作(&self, 操作: &欄の操作<配置情報の欄>) -> Self {
        Self {
            確定前: self.確定前.apply操作(操作),
            ..self.clone()
        }
    }

    /// インスペクターの先頭へ積む「配置情報」の項目。欄のListが空なら無い。部品が発した操作は、欄のListを添えて、その対象の物の操作として発する。
    pub fn 項目を組む(&self) -> Option<ノード<チャンク編集のパネルの変更>> {
        if self.欄list.欄().is_empty() {
            return None;
        }
        let 欄list = Arc::clone(&self.欄list);
        let 写す = move |操作| {
            チャンク編集のパネルの変更::配置情報(配置情報のパネルの変更::欄の操作 {
                欄list: Arc::clone(&欄list), 操作
            })
        };
        let 欄 = self.確定前.欄listの木を組む(self.欄list.欄()).into_iter().map(|木| 木.写す(写す.clone())).collect();
        Some(インスペクターの項目を組む("配置情報", 欄))
    }
}
