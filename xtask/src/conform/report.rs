//! @explain @contract 規約適合検査の報告。違反の一覧と警告の一覧を持ち、表示と終了コードを決める。
//! 終了コードを決めるのは違反の一覧だけであり、警告は表示するが終了コードを変えない。
//! 検査がGraphiteの生成物と認めて対象から外したファイルも、外した検査ごとに件数と名前を表示する。終了コードは変えない。
//! 検査した件数を報告する検査は、その件数も表示する。終了コードは変えない。
//! 注意して見るもの(行数と型の分量の健康診断)も、警告の後、成否の行の前に表示する。終了コードは変えず、違反の一覧には入れない。足した検査が無い報告は、注意して見るものの節を表示しない。

use std::process::ExitCode;

use super::graphiteのコード::対象外にした生成物;
use super::violation::違反;
use super::warning::警告;
use super::検査した件数の報告::検査した件数;
use super::注意して見るもの::注意して見るものList;

pub struct 検査の報告 {
    違反一覧: Vec<違反>,
    警告一覧: Vec<警告>,
    対象外にした生成物一覧: Vec<対象外にした生成物>,
    検査した件数一覧: Vec<検査した件数>,
    注意して見るもの: Option<注意して見るものList>,
}

impl 検査の報告 {
    pub const fn new(違反一覧: Vec<違反>, 警告一覧: Vec<警告>) -> Self {
        Self {
            違反一覧,
            警告一覧,
            対象外にした生成物一覧: Vec::new(),
            検査した件数一覧: Vec::new(),
            注意して見るもの: None,
        }
    }

    /// @explain 違反の件数。conform の時間の履歴に、成否を書くために読む。
    pub fn 違反の件数(&self) -> usize {
        self.違反一覧.len()
    }

    pub fn 対象外にした生成物を足す(mut self, 外した生成物: 対象外にした生成物) -> Self {
        self.対象外にした生成物一覧.push(外した生成物);
        self
    }

    pub fn 検査した件数を足す(mut self, 件数: 検査した件数) -> Self {
        self.検査した件数一覧.push(件数);
        self
    }

    /// @explain 注意して見るものを足した報告。行数と型の分量の経過観察が、それぞれのlistを足す。
    pub fn 注意して見るものを足す(mut self, 注意: 注意して見るものList) -> Self {
        self.注意して見るもの = Some(match self.注意して見るもの.take() {
            Some(足し済み) => 足し済み.合わせる(注意),
            None => 注意,
        });
        self
    }

    /// @purpose 違反の一覧。テストが、検査の工程が報告へ載せた違反を読むための口である。
    #[cfg(test)]
    pub fn 違反一覧(&self) -> &[違反] {
        &self.違反一覧
    }

    /// @purpose 警告の一覧。テストが、検査の工程が報告へ載せた警告を読むための口である。
    #[cfg(test)]
    pub fn 警告一覧(&self) -> &[警告] {
        &self.警告一覧
    }

    /// @purpose 対象から外した生成物の一覧。テストが、検査の工程が報告へ載せた外した生成物を読むための口である。
    #[cfg(test)]
    pub fn 対象外にした生成物一覧(&self) -> &[対象外にした生成物] {
        &self.対象外にした生成物一覧
    }

    /// @purpose 検査した件数の一覧。テストが、検査の工程が報告へ載せた件数を読むための口である。
    #[cfg(test)]
    pub fn 検査した件数一覧(&self) -> &[検査した件数] {
        &self.検査した件数一覧
    }

    /// @explain 2つの報告の違反と警告をそれぞれ繋いだ報告。
    pub fn 合わせる(mut self, 他: Self) -> Self {
        self.違反一覧.extend(他.違反一覧);
        self.警告一覧.extend(他.警告一覧);
        self.対象外にした生成物一覧.extend(他.対象外にした生成物一覧);
        self.検査した件数一覧.extend(他.検査した件数一覧);
        if let Some(注意) = 他.注意して見るもの {
            self = self.注意して見るものを足す(注意);
        }
        self
    }

    /// @explain @contract 対象から外した生成物と検査した件数と警告と注意して見るものを先に並べてから、違反の有無で成功か失敗かを表示し、その終了コードを返す。最後の行が成否の行になるように成否を最後に出す。
    pub fn 表示して終了コードを返す(self) -> ExitCode {
        for 外した生成物 in &self.対象外にした生成物一覧 {
            println!("{外した生成物}");
        }
        for 件数 in &self.検査した件数一覧 {
            println!("{件数}");
        }
        if !self.警告一覧.is_empty() {
            println!("[xtask] conform警告: 警告{}件(警告は終了コードを変えない)", self.警告一覧.len());
            for 警告 in &self.警告一覧 {
                println!("警告: {警告}");
            }
        }
        if let Some(注意) = &self.注意して見るもの {
            for 行 in 注意.表示の行list() {
                println!("{行}");
            }
        }
        if self.違反一覧.is_empty() {
            println!("[xtask] conform成功: 違反0件");
            return ExitCode::SUCCESS;
        }
        println!("[xtask] conform失敗: 違反{}件", self.違反一覧.len());
        for 違反 in &self.違反一覧 {
            println!("{違反}");
        }
        ExitCode::FAILURE
    }
}
