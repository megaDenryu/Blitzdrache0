//! 名前の付いた行ごとに、欄の数だけ値の指紋を並べた観測の表。担当するのは、表を基準値と照らし合わせることと、
//! 食い違ったときに今の表を基準値のファイルへ貼れる形で書き出すことである。
//!
//! 食い違いで今の表を書き出すのは、基準値を最初に得る手段がこの書き出しだけだからである。基準値は、作り直しの前の
//! コードでこの試験を`--nocapture`で走らせ、書き出された表を基準値のファイルへ貼って得る。

pub(super) struct 観測の行<const 欄の数: usize> {
    pub(super) 名前: String,
    pub(super) 欄の値: [u64; 欄の数],
}

pub(super) struct 観測の表<const 欄の数: usize> {
    表の名前: &'static str,
    欄の名前: [&'static str; 欄の数],
    行: Vec<観測の行<欄の数>>,
}

impl<const 欄の数: usize> 観測の表<欄の数> {
    pub(super) fn 生成する(表の名前: &'static str, 欄の名前: [&'static str; 欄の数], 行: Vec<観測の行<欄の数>>) -> Self {
        Self { 表の名前, 欄の名前, 行 }
    }

    /// 行の数と、行ごとの全欄が基準値と一致しなければ、今の表を書き出してから止める。
    pub(super) fn 基準値と照らし合わせる(&self, 基準値: &[[u64; 欄の数]]) {
        let 食い違い = self.基準値との食い違い(基準値);
        if 食い違い.is_empty() {
            return;
        }
        self.表として書き出す();
        panic!("{}が基準値と{}箇所食い違う: {}", self.表の名前, 食い違い.len(), 食い違い.join(", "));
    }

    fn 基準値との食い違い(&self, 基準値: &[[u64; 欄の数]]) -> Vec<String> {
        if self.行.len() != 基準値.len() {
            return vec![format!("行の数{}が基準値の{}行と違う", self.行.len(), 基準値.len())];
        }
        let 欄の名前 = self.欄の名前;
        self.行
            .iter()
            .zip(基準値)
            .flat_map(|(行, 基準)| (0..欄の数).filter(move |添字| 行.欄の値[*添字] != 基準[*添字]).map(move |添字| format!("{}の{}", 行.名前, 欄の名前[添字])))
            .collect()
    }

    fn 表として書き出す(&self) {
        println!("{}の今の観測(欄: {})", self.表の名前, self.欄の名前.join("・"));
        println!("pub(super) const 基準値: [[u64; 欄の数]; {}] = [", self.行.len());
        for 行 in &self.行 {
            let 欄の表記: Vec<String> = 行.欄の値.iter().map(|値| format!("{値:#018x}")).collect();
            println!("    [{}], // {}", 欄の表記.join(", "), 行.名前);
        }
        println!("];");
    }
}
