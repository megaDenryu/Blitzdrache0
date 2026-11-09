import { SpanC } from 'sengen-ui'
import { 表示の名前, type ファイルタブの表示 } from '../モデル/ファイルタブの表示.ts'
import { ファイル名の表示のクラス } from './style.css.ts'

// ファイル名の表示とは、狭い画面の上部バーに出す、選んでいるファイルの名前のことである。未保存のときは名前の後ろに示す。
export class ファイル名の表示 extends SpanC {
    constructor() {
        super({ class: ファイル名の表示のクラス })
    }

    映す(タブ: ファイルタブの表示 | null): this {
        return this.setTextContent(タブ === null ? 'ファイルなし' : 表示の名前(タブ))
    }
}
