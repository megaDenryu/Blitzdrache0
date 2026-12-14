import { DivC, span } from 'sengen-ui'
import { 押せるボタン } from '../../../シェル/道具のページの契約/index.ts'
import type { 下書き, 仕様編集のページの状態 } from '../ページの状態/index.ts'
import { 変更先の無くなった下書きの文のクラス, 変更先の無くなった下書きの行のクラス } from './style.css.ts'

// 変更先の無くなった下書きの行とは、変更先の行が無くなったか位置が変わった所へ書いていた文1つを、どの欄の文だったかと一緒に見せ、捨てる操作を付けた行のことである。
export class 変更先の無くなった下書きの行 extends DivC {
    constructor(下書き: 下書き, 状態: 仕様編集のページの状態) {
        super({ class: 変更先の無くなった下書きの行のクラス })
        this.childs([
            span({ text: `${下書き.変更先.呼び名}:` }),
            span({ class: 変更先の無くなった下書きの文のクラス, text: 下書き.文 }),
            new 押せるボタン('捨てる').onClick(() => 状態.変更先の無くなった下書きを捨てる(下書き)),
        ])
    }
}
