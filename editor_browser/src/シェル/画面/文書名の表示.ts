import { SpanC } from 'sengen-ui'
import { 表示の名前, type 文書タブの表示 } from '../モデル/文書タブの表示.ts'
import { 文書名の表示のクラス } from './style.css.ts'

// 文書名の表示とは、狭い画面の上の帯に出す、選んでいる文書の名前のことである。未保存のときは名前の後ろに示す。
export class 文書名の表示 extends SpanC {
    constructor() {
        super({ class: 文書名の表示のクラス })
    }

    映す(タブ: 文書タブの表示 | null): this {
        return this.setTextContent(タブ === null ? '文書なし' : 表示の名前(タブ))
    }
}
