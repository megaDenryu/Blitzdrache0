import { シートを更新する, type 仕様ファイル } from '../仕様ファイル.ts'
import type { Iファイルコマンド } from './ファイルコマンド.ts'

export class 値オブジェクトを削除するコマンド implements Iファイルコマンド {
    constructor(
        readonly シート識別子: string,
        readonly 位置: number,
    ) {}

    適用する(ファイル: 仕様ファイル): 仕様ファイル {
        return シートを更新する(ファイル, this.シート識別子, シート => シート.値オブジェクトを削除する(this.位置))
    }
}
