import type * as Y from 'yjs';
import { setRuleArgument } from './set-rules';

export function insertTypstSetting(text: Y.Text, setting: string, value: string) {
	const separator = value.indexOf(':');
	if (separator === -1) return;
	setRuleArgument(text, setting, value.slice(0, separator).trim(), value.slice(separator + 1).trim());
}
