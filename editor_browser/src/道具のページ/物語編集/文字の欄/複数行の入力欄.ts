import { DivC, TextAreaC } from 'sengen-ui'
import type { 文字の欄の変更先 } from '../操作/index.ts'
import type { 物語編集のページの状態 } from '../ページの状態/index.ts'
import { 入力中なら確定する, 欄に映す文 } from './下書きの扱い.ts'
import { 自動で伸びる枠のクラス, 重ねる文の属性, 複数行の欄のクラス } from './style.css.ts'

// 複数行の入力欄とは、文字の欄1つの複数行の入力欄のことである。ブロックの文と章の意図メモに使う。
// 入力欄は枠の中に置き、高さは文の量と幅に従って自動で決まる(合わせ方は style.css.ts の自動で伸びる枠)。入力欄の文が変わるたびに、その文を枠の属性へ書き写す。
// 打つたびに下書きを置き、確定(change と blur)で送る。変更先は映すたびに受け取る。
// 入力欄に出す文は、下書きがあれば下書きの文、無ければ最後に映した物語帳の値である。入力中の欄へ同じ文を書き戻すとキャレットが飛ぶため、違うときだけ書く。
export class 複数行の入力欄 extends DivC {
    protected readonly 欄: TextAreaC
    private 変更先: 文字の欄の変更先 | undefined

    constructor(
        private readonly 状態: 物語編集のページの状態,
        補助の文: string,
        枠の追加のクラス?: string,
    ) {
        super({ class: 枠の追加のクラス === undefined ? 自動で伸びる枠のクラス : [自動で伸びる枠のクラス, 枠の追加のクラス] })
        this.欄 = new TextAreaC({ class: 複数行の欄のクラス, rows: 1, placeholder: 補助の文, spellcheck: false })
        this.欄.onInput(() => this.打った())
        this.欄.onChange(() => this.確定した())
        this.欄.onBlur(() => this.確定した())
        this.child(this.欄)
    }

    映す(変更先: 文字の欄の変更先): void {
        this.変更先 = 変更先
        const 文 = 欄に映す文(this.状態, 変更先)
        if (this.欄.getValue() === 文) return
        this.欄.setValue(文)
        this.重ねる文を合わせる()
    }

    文を読む(): string {
        return this.欄.getValue()
    }

    private 打った(): void {
        this.重ねる文を合わせる()
        if (this.変更先 !== undefined) this.状態.下書きを置く(this.変更先, this.欄.getValue())
    }

    private 確定した(): void {
        if (this.変更先 !== undefined) 入力中なら確定する(this.状態, this.変更先)
    }

    private 重ねる文を合わせる(): void {
        this.setAttribute(重ねる文の属性, this.欄.getValue())
    }
}
