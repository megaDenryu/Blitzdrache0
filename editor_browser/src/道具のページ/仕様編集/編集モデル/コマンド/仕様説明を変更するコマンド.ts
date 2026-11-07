import { シートを更新する, type 仕様ファイル } from '../仕様ファイル.ts'
import type { Iファイルコマンド } from './ファイルコマンド.ts'

export class 仕様説明を変更するコマンド implements Iファイルコマンド {
    constructor(
        readonly シート識別子: string,
        readonly 新説明: string,
    ) {}

    適用する(ファイル: 仕様ファイル): 仕様ファイル {
        return シートを更新する(ファイル, this.シート識別子, シート => シート.説明を変更する(this.新説明))
    }
}
