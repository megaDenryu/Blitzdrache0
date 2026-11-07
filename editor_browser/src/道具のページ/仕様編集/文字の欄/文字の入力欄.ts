import { TextInputC } from 'sengen-ui'
import type { 仕様データの素データ } from '../../../生成/仕様編集.ts'
import type { 仕様編集のページの状態 } from '../ページの状態/index.ts'
import type { 欄の指定 } from './欄の指定.ts'
import { 文字の入力欄のクラス } from './style.css.ts'

// 文字の入力欄とは、文字の欄1つの1行の入力欄のことである。打つたびに下書きを置き、確定(change と blur。Enter で change が起き、IME の変換中の Enter では起きない)で送る。
// 入力欄に出す文は、下書きがあれば下書きの文、無ければ最後に映したファイルの値である。入力中の欄へ同じ文を書き戻すとキャレットが飛ぶため、違うときだけ書く。
export class 文字の入力欄 extends TextInputC {
    private 欄: 欄の指定 | undefined

    constructor(
        private readonly 状態: 仕様編集のページの状態,
        補助の文: string,
    ) {
        super({ class: 文字の入力欄のクラス, placeholder: 補助の文 })
        this.onInput(() => this.打った())
        this.onChange(() => this.確定した())
        this.onBlur(() => this.確定した())
    }

    映す(欄: 欄の指定, ファイル: 仕様データの素データ): void {
        this.欄 = 欄
        const 文 = this.状態.下書き(欄)?.文 ?? 欄.値を読む(ファイル)
        if (this.getValue() !== 文) this.setValue(文)
    }

    // 入力欄へ打たずに値を置くとき(メディアのセルへファイルや文字を落としたとき)。打ったときと同じく、下書きに置いてから確定する。
    落とされた値を確定する(文: string): void {
        if (this.欄 === undefined) return
        this.setValue(文)
        this.状態.下書きを置く(this.欄, 文)
        this.状態.確定する(this.欄)
    }

    private 打った(): void {
        if (this.欄 !== undefined) this.状態.下書きを置く(this.欄, this.getValue())
    }

    private 確定した(): void {
        if (this.欄 !== undefined) this.状態.入力中なら確定する(this.欄)
    }
}
