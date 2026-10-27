import { SpanC } from 'sengen-ui'
import { メモの状態表示のクラス, 未送信の状態 } from './style.css.ts'

// メモの状態表示とは、入力欄の文が、エディターの文と一致しているか、未送信の編集があるかを示す文のことである。
export class メモの状態表示 extends SpanC {
    constructor() {
        super({ class: メモの状態表示のクラス })
    }

    映す(未送信か: boolean): this {
        this.setTextContent(未送信か ? '未送信の編集がある。送るを押すと、文全体をエディターへ送る' : 'エディターの文と一致している')
        return this.toggleAttribute(未送信の状態.attribute, 未送信か, 未送信の状態.value.未送信)
    }
}
