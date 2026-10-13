//! 視点の位置の並び。視点ごとの描画資源を、呼び出し側へ渡した番号の位置に並べ、位置ごとの世代で古い番号を見分ける。
//!
//! 位置が世代を持つのは、消した位置を次に作る視点へ使い回しても、古い番号を世代の食い違いで見分けるためである。
//! この型は位置と世代だけを持ち、外した視点を破棄待ちへ預けることと生成の材料は、持ち主の`視点ごとの描画資源の表`が持つ。

use super::視点ごとの描画資源の番号;
use crate::error::視点ごとの描画資源Error;
use crate::renderer::視点ごとの描画資源def::視点ごとの描画資源;

/// 並びの1つの位置。`資源`が`None`の位置は、消した後で次に作る視点を待っている。
struct 視点の位置 {
    世代: u32,
    資源: Option<視点ごとの描画資源>,
}

/// 番号の位置に並べた視点ごとの描画資源。
#[derive(Default)]
pub(in crate::renderer) struct 視点の位置の並び {
    位置一覧: Vec<視点の位置>,
}

impl 視点の位置の並び {
    /// 空いている位置があれば使い回し、無ければ末尾へ足して、その位置を指す番号を返す。
    pub(in crate::renderer) fn 足す(&mut self, 資源: 視点ごとの描画資源) -> 視点ごとの描画資源の番号 {
        if let Some((位置, 空き)) = self.位置一覧.iter_mut().enumerate().find(|(_, 位置)| 位置.資源.is_none()) {
            空き.資源 = Some(資源);
            return 視点ごとの描画資源の番号::new(位置, 空き.世代);
        }
        self.位置一覧.push(視点の位置 { 世代: 0, 資源: Some(資源) });
        視点ごとの描画資源の番号::new(self.位置一覧.len() - 1, 0)
    }

    /// 番号が指す視点を外して返し、その位置の世代を進める。番号はここで使い切る。
    pub(in crate::renderer) fn try_外す(&mut self, 番号: 視点ごとの描画資源の番号) -> Result<視点ごとの描画資源, 視点ごとの描画資源Error> {
        let 位置 = self.try_位置(&番号)?;
        let 外す位置 = &mut self.位置一覧[位置];
        外す位置.世代 = 外す位置.世代.wrapping_add(1);
        Ok(外す位置.資源.take().unwrap_or_else(|| panic!("番号で確かめた位置{位置}に視点ごとの描画資源が無い")))
    }

    /// 番号の世代が並びのその位置の世代と同じで、その位置に視点があるときだけ位置を返す。
    pub(in crate::renderer) fn try_位置(&self, 番号: &視点ごとの描画資源の番号) -> Result<usize, 視点ごとの描画資源Error> {
        match self.位置一覧.get(番号.位置()) {
            Some(位置) if 位置.世代 == 番号.世代() && 位置.資源.is_some() => Ok(番号.位置()),
            見つけた位置 => Err(視点ごとの描画資源Error::古い番号 {
                位置: 番号.位置(),
                番号の世代: 番号.世代(),
                表の世代: 見つけた位置.map_or(0, |位置| 位置.世代),
            }),
        }
    }

    /// 前提: `位置`は同じフレームの中で`try_位置`が返した位置である。
    pub(in crate::renderer) fn 位置の視点(&self, 位置: usize) -> &視点ごとの描画資源 {
        self.位置一覧.get(位置).and_then(|位置| 位置.資源.as_ref()).unwrap_or_else(|| panic!("番号で確かめた位置{位置}に視点ごとの描画資源が無い"))
    }

    /// 前提: `位置`は同じフレームの中で`try_位置`が返した位置である。
    pub(in crate::renderer) fn 位置の視点mut(&mut self, 位置: usize) -> &mut 視点ごとの描画資源 {
        self.位置一覧.get_mut(位置).and_then(|位置| 位置.資源.as_mut()).unwrap_or_else(|| panic!("番号で確かめた位置{位置}に視点ごとの描画資源が無い"))
    }

    pub(in crate::renderer) fn iter生きている視点mut(&mut self) -> impl Iterator<Item = &mut 視点ごとの描画資源> + '_ {
        self.位置一覧.iter_mut().filter_map(|位置| 位置.資源.as_mut())
    }

    /// 消されずに残っている視点をすべて外して返す。レンダラーの破棄のときだけ使う。
    pub(in crate::renderer) fn 残っている視点を全て外す(&mut self) -> Vec<視点ごとの描画資源> {
        self.位置一覧.iter_mut().filter_map(|位置| 位置.資源.take()).collect()
    }
}
