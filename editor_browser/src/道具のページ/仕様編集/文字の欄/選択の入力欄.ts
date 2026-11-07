import { SelectC } from 'sengen-ui'
import type { 仕様データの素データ } from '../../../生成/仕様編集.ts'
import type { 仕様編集のページの状態 } from '../ページの状態/index.ts'
import type { 欄の指定 } from './欄の指定.ts'
import { 選択の入力欄のクラス } from './style.css.ts'

// 選択の入力欄とは、選択肢から1つを選ぶ入力欄のことである。選んだ時点で、文字の欄の確定と同じく下書きに置いて送る。
// 選択肢の並びが変わったときは、持ち主が作り直す。
export class 選択の入力欄 extends SelectC {
    private 欄: 欄の指定 | undefined

    constructor(
        private readonly 状態: 仕様編集のページの状態,
        選択肢List: readonly string[],
    ) {
        super({ class: 選択の入力欄のクラス, options: 選択肢List.map((選択肢) => ({ value: 選択肢, text: 選択肢 })) })
        this.onSelectChange(() => this.選んだ())
    }

    映す(欄: 欄の指定, ファイル: 仕様データの素データ): void {
        this.欄 = 欄
        const 文 = this.状態.下書き(欄)?.文 ?? 欄.値を読む(ファイル)
        if (this.getValue() !== 文) this.setValue(文)
    }

    private 選んだ(): void {
        if (this.欄 === undefined) return
        this.状態.下書きを置く(this.欄, this.getValue())
        this.状態.確定する(this.欄)
    }
}
