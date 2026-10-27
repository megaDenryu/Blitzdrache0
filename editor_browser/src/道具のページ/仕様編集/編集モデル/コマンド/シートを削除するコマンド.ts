import type { 仕様文書 } from '../仕様文書.ts'
import type { I文書コマンド } from './文書コマンド.ts'

// 識別子に当たる仕様シートを削除するコマンド。最後の1枚は消さない。
export class シートを削除するコマンド implements I文書コマンド {
    constructor(readonly シート識別子: string) {}

    適用する(文書: 仕様文書): 仕様文書 {
        if (文書.length <= 1) return 文書
        return 文書.filter(シート => シート.識別子 !== this.シート識別子)
    }
}
