//! @explain @purpose 番号で指す位置List。レンダラーが呼び出し側へ番号で渡す資源(視点ごとの描画資源・メインでないウインドウの描画先)を、番号の位置に並べ、位置ごとの世代で古い番号を見分ける。
//!
//! 位置が世代を持つのは、消した位置を次に作る資源へ使い回しても、古い番号を世代の食い違いで見分けるためである。
//! この型は位置と世代だけを持ち、番号の型と、外した資源を破棄待ちへ預けることは、持ち主の表が持つ。2つの表が同じ順を使い、位置と世代の規則を1か所に置く。

/// @explain 番号が指す位置と、その番号を渡したときの位置の世代。番号の型が持ち、並びへ渡すときにこの値へ写す。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::renderer) struct 位置と世代 {
    pub(in crate::renderer) 位置: usize,
    pub(in crate::renderer) 世代: u32,
}

/// @explain 番号の世代が列のその位置の世代と違うときの、番号と列の値。表がそれぞれの型付きの失敗へ写す。
#[derive(Debug, Clone, Copy)]
pub(in crate::renderer) struct 古い番号 {
    pub(in crate::renderer) 位置: usize,
    pub(in crate::renderer) 番号の世代: u32,
    pub(in crate::renderer) 表の世代: u32,
}

/// @explain 列の1つの位置。`資源`が`None`の位置は、消した後で次に作る資源を待っている。
struct 番号で指す位置<資源> {
    世代: u32,
    資源: Option<資源>,
}

pub(in crate::renderer) struct 番号で指す位置List<資源> {
    位置一覧: Vec<番号で指す位置<資源>>,
}

impl<資源> Default for 番号で指す位置List<資源> {
    fn default() -> Self {
        Self { 位置一覧: Vec::new() }
    }
}

impl<資源> 番号で指す位置List<資源> {
    /// @explain 空いている位置があれば使い回し、無ければ末尾へ足して、その位置と世代を返す。
    pub(in crate::renderer) fn 足す(&mut self, 資源: 資源) -> 位置と世代 {
        if let Some((位置, 空き)) = self.位置一覧.iter_mut().enumerate().find(|(_, 位置)| 位置.資源.is_none()) {
            空き.資源 = Some(資源);
            return 位置と世代 { 位置, 世代: 空き.世代 };
        }
        self.位置一覧.push(番号で指す位置 { 世代: 0, 資源: Some(資源) });
        位置と世代 {
            位置: self.位置一覧.len() - 1, 世代: 0
        }
    }

    /// @explain 番号が指す資源を外して返し、その位置の世代を進める。
    pub(in crate::renderer) fn try_外す(&mut self, 番号: 位置と世代) -> Result<資源, 古い番号> {
        let 位置 = self.try_位置(番号)?;
        let 外す位置 = &mut self.位置一覧[位置];
        外す位置.世代 = 外す位置.世代.wrapping_add(1);
        Ok(外す位置.資源.take().unwrap_or_else(|| panic!("番号で確かめた位置{位置}に資源が無い")))
    }

    /// @explain 番号の世代が列のその位置の世代と同じで、その位置に資源があるときだけ位置を返す。
    pub(in crate::renderer) fn try_位置(&self, 番号: 位置と世代) -> Result<usize, 古い番号> {
        match self.位置一覧.get(番号.位置) {
            Some(位置) if 位置.世代 == 番号.世代 && 位置.資源.is_some() => Ok(番号.位置),
            見つけた位置 => Err(古い番号 {
                位置: 番号.位置,
                番号の世代: 番号.世代,
                表の世代: 見つけた位置.map_or(0, |位置| 位置.世代),
            }),
        }
    }

    /// @contract 前提: `位置`は同じフレームの中で`try_位置`が返した位置である。
    pub(in crate::renderer) fn 位置の資源(&self, 位置: usize) -> &資源 {
        self.位置一覧.get(位置).and_then(|位置| 位置.資源.as_ref()).unwrap_or_else(|| panic!("番号で確かめた位置{位置}に資源が無い"))
    }

    /// @contract 前提: `位置`は同じフレームの中で`try_位置`が返した位置である。
    pub(in crate::renderer) fn 位置の資源mut(&mut self, 位置: usize) -> &mut 資源 {
        self.位置一覧.get_mut(位置).and_then(|位置| 位置.資源.as_mut()).unwrap_or_else(|| panic!("番号で確かめた位置{位置}に資源が無い"))
    }

    /// @explain 消されずに残っている資源を、位置の順に返す。
    pub(in crate::renderer) fn iter生きている資源(&self) -> impl Iterator<Item = &資源> + '_ {
        self.位置一覧.iter().filter_map(|位置| 位置.資源.as_ref())
    }

    pub(in crate::renderer) fn iter生きている資源mut(&mut self) -> impl Iterator<Item = &mut 資源> + '_ {
        self.位置一覧.iter_mut().filter_map(|位置| 位置.資源.as_mut())
    }

    /// @explain 消されずに残っている資源をすべて外して返す。レンダラーの破棄のときだけ使う。
    pub(in crate::renderer) fn 残っている資源を全て外す(&mut self) -> Vec<資源> {
        self.位置一覧.iter_mut().filter_map(|位置| 位置.資源.take()).collect()
    }
}
