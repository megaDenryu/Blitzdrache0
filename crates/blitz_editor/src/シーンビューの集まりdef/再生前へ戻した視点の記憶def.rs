//! 再生前へ戻した視点の記憶: 再生停止で視点を戻した番号を持ち、直後の地面の載せ直しではその番号の注視点を保つ。
//! 記憶は次のファイルの変更で1回だけ使う。地面の反映に失敗した場合にも取り上げる順は同じである。

use super::シーンビューが映す地面def::シーンビューが映す地面;
use super::再生前のシーンビューの視点def::再生前のシーンビューの視点;
use crate::ファイルの変更の種類def::ファイルの変更Kind;
use crate::開いているシーンビューの管理def::開いているシーンビューの管理;
use blitz_chunk_editing_core::世界のファイル;
use blitz_chunk_editing_view::地面の表示Error;
use blitz_editor_view::シーンビューの番号;
use blitz_render::レンダラー;

// 再生前へ戻した視点の記憶とは、次の地面の反映で注視点を保つシーンビューの番号の集まりのことである。
#[derive(Default)]
pub(super) struct 再生前へ戻した視点の記憶 {
    番号list: Vec<シーンビューの番号>,
}

impl 再生前へ戻した視点の記憶 {
    pub(super) fn 戻す(&mut self, 視点: 再生前のシーンビューの視点, シーンビュー管理: &mut 開いているシーンビューの管理) {
        self.番号list = 視点.戻す(シーンビュー管理);
    }

    pub(super) fn try_地面を反映して注視点を揃える(
        self,
        地面: &mut シーンビューが映す地面,
        シーンビュー管理: &mut 開いているシーンビューの管理,
        レンダラー: &mut レンダラー,
        ファイル: Option<&世界のファイル>,
        変更の種類: &ファイルの変更Kind,
    ) -> Result<(), 地面の表示Error> {
        let 戻した = self.番号list;
        if let Some(中心の地面) = 地面.try_onファイルが変わった(レンダラー, ファイル, 変更の種類)? {
            let 移す = シーンビュー管理.開いているシーンビューmapmut().iterシーンビューmut().filter(|(番号, _)| !戻した.contains(番号));
            移す.for_each(|(_, シーンビュー)| シーンビュー.視野mut().シーンビューのカメラmut().set注視点(中心の地面));
        }
        Ok(())
    }
}
