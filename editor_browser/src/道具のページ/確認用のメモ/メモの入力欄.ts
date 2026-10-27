import { TextAreaC } from 'sengen-ui'
import { メモの入力欄のクラス } from './style.css.ts'

// メモの入力欄とは、確認用のメモの文を書き換える複数行の入力欄のことである。
export class メモの入力欄 extends TextAreaC {
    constructor(最初の文: string) {
        super({ value: 最初の文, class: メモの入力欄のクラス, spellcheck: false })
    }

    文を映す(文: string): this {
        return this.setValue(文)
    }
}
