import { TextInputC } from 'sengen-ui'
import { 入力欄のクラス } from '../../../シェル/道具のページの契約/index.ts'
import type { 文字の欄の変更先 } from '../操作/index.ts'
import type { 物語編集のページの状態 } from '../ページの状態/index.ts'
import { 入力中なら確定する, 欄に映す文 } from './下書きの扱い.ts'
import { 一行の入力欄のクラス } from './style.css.ts'

// 一行の入力欄とは、文字の欄1つの1行の入力欄のことである。章の表題と登場人物の名前に使う。
// 打つたびに下書きを置き、確定(change と blur。1行の欄は Enter で change が起き、IME の変換中の Enter では起きない)で送る。
// 変更先は映すたびに受け取る。章を選び直したとき、同じ入力欄が別の章の欄になるためである。
// 入力欄に出す文は、下書きがあれば下書きの文、無ければ最後に映した物語帳の値である。入力中の欄へ同じ文を書き戻すとキャレットが飛ぶため、違うときだけ書く。
export class 一行の入力欄 extends TextInputC {
    private 変更先: 文字の欄の変更先 | undefined

    constructor(
        private readonly 状態: 物語編集のページの状態,
        補助の文: string,
    ) {
        super({ class: [入力欄のクラス, 一行の入力欄のクラス], placeholder: 補助の文 })
        this.onInput(() => this.打った())
        this.onChange(() => this.確定した())
        this.onBlur(() => this.確定した())
    }

    映す(変更先: 文字の欄の変更先): void {
        this.変更先 = 変更先
        const 文 = 欄に映す文(this.状態, 変更先)
        if (this.getValue() !== 文) this.setValue(文)
    }

    private 打った(): void {
        if (this.変更先 !== undefined) this.状態.下書きを置く(this.変更先, this.getValue())
    }

    private 確定した(): void {
        if (this.変更先 !== undefined) 入力中なら確定する(this.状態, this.変更先)
    }
}
