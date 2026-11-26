//! 記録を始めたテストのスレッドでだけ時間と回数を足し合わせる。結果を写したら呼び出しと一緒に消す。

macro_rules! 測る {
    ($段:literal, $計算:expr) => {{
        #[cfg(test)]
        let _計時 = $crate::段の時間の計測足場::計時を始める($段);
        $計算
    }};
}
pub(crate) use 測る;

#[cfg(test)]
mod 記録 {
    //! 1フレームの計時と、識別子を作った回数を収める。

    use std::cell::RefCell;
    use std::time::{Duration, Instant};

    use crate::{単独の操作, 操作の層の中身, 属性の層};

    #[derive(Clone, Copy, PartialEq, Eq)]
    pub(crate) enum 記録するもの {
        内訳,
        箱,
        識別子数,
    }

    pub(crate) const 箱を当てる段: &str = "層 手作業の箱";

    pub(crate) struct フレームの記録 {
        種類: 記録するもの,
        始め: Instant,
        段list: Vec<(&'static str, Duration, usize)>,
        pub(crate) 追えない角の数: Option<usize>,
        pub(crate) 作った頂点の識別子の数: usize,
        pub(crate) 作った面の識別子の数: usize,
    }

    thread_local! {
        static 記録: RefCell<Option<フレームの記録>> = const { RefCell::new(None) };
    }

    pub(crate) fn 始める(種類: 記録するもの) {
        let 段list = Vec::with_capacity(20);
        記録.with(|記録のセル| {
            *記録のセル.borrow_mut() = Some(フレームの記録 {
                種類,
                始め: Instant::now(),
                段list,
                追えない角の数: None,
                作った頂点の識別子の数: 0,
                作った面の識別子の数: 0,
            });
        });
    }

    pub(crate) fn 終える() -> フレームの記録 {
        記録.with(|記録のセル| match 記録のセル.borrow_mut().take() {
            Some(フレーム) => フレーム,
            None => panic!("記録を始めていない"),
        })
    }

    impl フレームの記録 {
        pub(crate) fn 段の時間と回数(&self, 名前: &str) -> (Duration, usize) {
            self.段list.iter().find(|(段, _, _)| *段 == 名前).map(|(_, 時間, 回数)| (*時間, *回数)).unwrap_or_default()
        }

        fn 時間を足す(&mut self, 名前: &'static str, 時間: Duration) {
            if let Some((_, 合計, 回数)) = self.段list.iter_mut().find(|(段, _, _)| *段 == 名前) {
                *合計 += 時間;
                *回数 += 1;
            } else {
                self.段list.push((名前, 時間, 1));
            }
        }
    }

    pub(crate) struct 段の計時 {
        名前: &'static str,
        始め: Instant,
    }

    pub(crate) fn 計時を始める(名前: &'static str) -> Option<段の計時> {
        let 測る = 記録.with(|記録のセル| 記録のセル.borrow().as_ref().is_some_and(|フレーム| {
            フレーム.種類 == 記録するもの::内訳 || (フレーム.種類 == 記録するもの::箱 && 名前 == 箱を当てる段)
        }));
        測る.then(|| 段の計時 { 名前, 始め: Instant::now() })
    }

    impl Drop for 段の計時 {
        fn drop(&mut self) {
            let 時間 = self.始め.elapsed();
            記録.with(|記録のセル| {
                if let Some(フレーム) = 記録のセル.borrow_mut().as_mut() {
                    フレーム.時間を足す(self.名前, 時間);
                }
            });
        }
    }

    pub(crate) fn 層の計時を始める(中身: &操作の層の中身) -> Option<段の計時> {
        let 名前 = match 中身 {
            操作の層の中身::手作業の箱(_) => 箱を当てる段,
            操作の層の中身::単独の操作(単独の操作::鏡に映す(_)) => "層 鏡",
            操作の層の中身::単独の操作(単独の操作::面取りする { .. }) => "層 面取り",
            操作の層の中身::UVの層(_) => "層 UV",
            操作の層の中身::属性の層(属性の層::スキン(_)) => "層 スキン",
            操作の層の中身::属性の層(属性の層::シェイプキー(_)) => "層 シェイプキー",
            操作の層の中身::属性の層(属性の層::材質(_)) => "層 材質",
        };
        計時を始める(名前)
    }

    pub(crate) fn 強さを当てたことを記録する() {
        記録.with(|記録のセル| {
            if let Some(フレーム) = 記録のセル.borrow_mut().as_mut().filter(|フレーム| フレーム.種類 == 記録するもの::内訳) {
                let 時間 = フレーム.始め.elapsed();
                フレーム.時間を足す("層 シェイプキー", 時間);
            }
        });
    }

    pub(crate) fn 追えない角を数える<値>(追えた角list: &[Option<値>]) {
        記録.with(|記録のセル| {
            if let Some(フレーム) = 記録のセル.borrow_mut().as_mut().filter(|フレーム| フレーム.種類 == 記録するもの::内訳) {
                フレーム.追えない角の数 = Some(追えた角list.iter().filter(|角| 角.is_none()).count());
            }
        });
    }

    pub(crate) fn 識別子を数える(頂点か: bool) {
        記録.with(|記録のセル| {
            if let Some(フレーム) = 記録のセル.borrow_mut().as_mut().filter(|フレーム| フレーム.種類 == 記録するもの::識別子数) {
                if 頂点か {
                    フレーム.作った頂点の識別子の数 += 1;
                } else {
                    フレーム.作った面の識別子の数 += 1;
                }
            }
        });
    }
}

#[cfg(test)]
pub(crate) use 記録::*;
