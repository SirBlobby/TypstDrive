type Node =
	| { kind: 'text'; text: string }
	| { kind: 'value'; path: string }
	| { kind: 'block'; name: 'if' | 'unless' | 'each'; path: string; body: Node[]; otherwise: Node[] };

interface Scope {
	data: unknown;
	item: unknown;
	index: number;
}

const TAG = /\{\{\s*([#/]?)\s*([^}]*?)\s*\}\}/g;
const BLOCK_NAMES = ['if', 'unless', 'each'] as const;

export class TemplateError extends Error {}

function parse(template: string): Node[] {
	const root: Node[] = [];
	const stack: { node: Extract<Node, { kind: 'block' }>; inElse: boolean }[] = [];
	const target = () => {
		const top = stack[stack.length - 1];
		if (!top) return root;
		return top.inElse ? top.node.otherwise : top.node.body;
	};
	let last = 0;
	for (const match of template.matchAll(TAG)) {
		const start = match.index ?? 0;
		if (start > last) target().push({ kind: 'text', text: template.slice(last, start) });
		last = start + match[0].length;
		const [, marker, body] = match;
		if (marker === '#') {
			const [name, path = ''] = body.split(/\s+/, 2);
			if (!BLOCK_NAMES.includes(name as (typeof BLOCK_NAMES)[number])) throw new TemplateError(`Unknown block {{#${name}}}`);
			const node: Extract<Node, { kind: 'block' }> = { kind: 'block', name: name as 'if' | 'unless' | 'each', path, body: [], otherwise: [] };
			target().push(node);
			stack.push({ node, inElse: false });
		} else if (marker === '/') {
			const top = stack.pop();
			if (!top || top.node.name !== body) throw new TemplateError(`{{/${body}}} does not close an open block`);
		} else if (body === 'else') {
			const top = stack[stack.length - 1];
			if (!top || top.node.name === 'each') throw new TemplateError('{{else}} belongs inside {{#if}} or {{#unless}}');
			top.inElse = true;
		} else {
			target().push({ kind: 'value', path: body });
		}
	}
	if (last < template.length) target().push({ kind: 'text', text: template.slice(last) });
	if (stack.length) throw new TemplateError(`{{#${stack[stack.length - 1].node.name}}} is never closed`);
	return root;
}

function lookup(path: string, scope: Scope): unknown {
	if (path === '@index') return scope.index;
	if (path === 'this') return scope.item;
	const [head, ...rest] = path.split('.');
	let value: unknown = head === 'this' ? scope.item : head === 'data' ? scope.data : (scope.item as Record<string, unknown> | null)?.[head];
	for (const part of rest) {
		if (value === null || typeof value !== 'object') return undefined;
		value = (value as Record<string, unknown>)[part];
	}
	return value;
}

export function escapeHtml(value: unknown): string {
	if (value === null || value === undefined) return '';
	const text = typeof value === 'object' ? JSON.stringify(value) : String(value);
	return text.replace(/[&<>"']/g, (character) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[character]!);
}

function truthy(value: unknown) {
	return Array.isArray(value) ? value.length > 0 : Boolean(value);
}

function renderNodes(nodes: Node[], scope: Scope): string {
	let output = '';
	for (const node of nodes) {
		if (node.kind === 'text') output += node.text;
		else if (node.kind === 'value') output += escapeHtml(lookup(node.path, scope));
		else if (node.name === 'each') {
			const list = lookup(node.path, scope);
			if (Array.isArray(list)) list.forEach((item, index) => (output += renderNodes(node.body, { data: scope.data, item, index })));
		} else {
			const condition = truthy(lookup(node.path, scope));
			const show = node.name === 'if' ? condition : !condition;
			output += renderNodes(show ? node.body : node.otherwise, scope);
		}
	}
	return output;
}

export function renderTemplate(template: string, data: unknown): string {
	return renderNodes(parse(template), { data, item: null, index: 0 });
}
