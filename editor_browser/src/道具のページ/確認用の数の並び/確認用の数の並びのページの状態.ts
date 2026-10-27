// 確認用の数の並びのページの状態とは、確認用の数の並びの文書タブ1つにつき1つ持つ、選んでいる位置と入力の途中の整数の文のことである。
// 画面の幅の区分が変わって配置が作り直されても、この状態は残る。
export class 確認用の数の並びのページの状態 {
    private 選んでいる位置の今: number | null = null
    private 値の下書きの今 = ''

    選んでいる位置(): number | null {
        return this.選んでいる位置の今
    }

    位置を選ぶ(位置: number | null): void {
        this.選んでいる位置の今 = 位置
    }

    // 並びが縮んで、選んでいた位置が並びの外になったときは、選びを外す。
    並びの長さに合わせる(長さ: number): void {
        if (this.選んでいる位置の今 !== null && this.選んでいる位置の今 >= 長さ) this.選んでいる位置の今 = null
    }

    値の下書き(): string {
        return this.値の下書きの今
    }

    値の下書きを置く(文: string): void {
        this.値の下書きの今 = 文
    }

    // 下書きが整数として読めるときだけ、その整数を返す。送れる整数(安全な整数の範囲)に限る。
    入力された整数(): number | null {
        const 文 = this.値の下書きの今.trim()
        if (文 === '') return null
        const 値 = Number(文)
        return Number.isSafeInteger(値) ? 値 : null
    }
}
