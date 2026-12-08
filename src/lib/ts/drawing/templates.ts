export interface ShapeSkeleton {
    type: 'rectangle' | 'ellipse' | 'diamond' | 'arrow' | 'text' | 'line';
    id?: string;
    x: number;
    y: number;
    width?: number;
    height?: number;
    text?: string;
    label?: { text: string };
    start?: { id: string };
    end?: { id: string };
    points?: [number, number][];
    strokeStyle?: 'solid' | 'dashed';
}

export interface BuiltInTemplate {
    id: string;
    name: string;
    description: string;
    icon: string;
    shapes: ShapeSkeleton[];
}

function box(id: string, x: number, y: number, text: string, type: ShapeSkeleton['type'] = 'rectangle'): ShapeSkeleton {
    return { type, id, x, y, width: 180, height: 70, label: { text } };
}

function arrow(from: string, to: string, x: number, y: number): ShapeSkeleton {
    return { type: 'arrow', x, y, start: { id: from }, end: { id: to } };
}

const flowchart: ShapeSkeleton[] = [
    box('start', 0, 0, 'Start', 'ellipse'),
    box('step', 0, 140, 'Do something'),
    box('decision', 0, 280, 'Done?', 'diamond'),
    box('end', 0, 440, 'End', 'ellipse'),
    box('again', 280, 280, 'Try again'),
    arrow('start', 'step', 90, 70),
    arrow('step', 'decision', 90, 210),
    arrow('decision', 'end', 90, 350),
    arrow('decision', 'again', 180, 315),
    arrow('again', 'step', 370, 280)
];

const mindMap: ShapeSkeleton[] = [
    box('centre', 300, 200, 'Main idea', 'ellipse'),
    box('one', 0, 0, 'Idea 1'),
    box('two', 600, 0, 'Idea 2'),
    box('three', 0, 400, 'Idea 3'),
    box('four', 600, 400, 'Idea 4'),
    arrow('centre', 'one', 320, 220),
    arrow('centre', 'two', 460, 220),
    arrow('centre', 'three', 320, 260),
    arrow('centre', 'four', 460, 260)
];

const timeline: ShapeSkeleton[] = [
    { type: 'line', x: 0, y: 100, points: [[0, 0], [900, 0]] },
    ...[0, 1, 2, 3].flatMap((index): ShapeSkeleton[] => [
        { type: 'ellipse', x: 100 + index * 230, y: 90, width: 20, height: 20 },
        { type: 'text', x: 60 + index * 230, y: 40, text: `Step ${index + 1}` },
        { type: 'text', x: 60 + index * 230, y: 130, text: 'Date' }
    ])
];

export const builtInTemplates: BuiltInTemplate[] = [
    { id: 'blank', name: 'Blank', description: 'An empty canvas', icon: 'mdi:file-outline', shapes: [] },
    { id: 'flowchart', name: 'Flowchart', description: 'Steps, a decision and arrows', icon: 'mdi:sitemap-outline', shapes: flowchart },
    { id: 'mind-map', name: 'Mind map', description: 'A main idea with branches', icon: 'mdi:head-lightbulb-outline', shapes: mindMap },
    { id: 'timeline', name: 'Timeline', description: 'Four steps on a line', icon: 'mdi:timeline-outline', shapes: timeline }
];

export type TemplateChoice = { kind: 'built-in'; id: string } | { kind: 'drawing'; id: string };

export function templateParameter(choice: TemplateChoice) {
    return `${choice.kind}:${choice.id}`;
}

export function parseTemplateParameter(value: string | null): TemplateChoice | null {
    if (!value) return null;
    const [kind, id] = value.split(':');
    if (kind === 'built-in' && builtInTemplates.some((template) => template.id === id && template.shapes.length > 0)) return { kind, id };
    if (kind === 'drawing' && id) return { kind, id };
    return null;
}

export async function fetchDrawingTemplates(): Promise<{ id: string; title: string }[]> {
    try {
        const res = await fetch('/api/drawings/templates');
        return res.ok ? await res.json() : [];
    } catch {
        return [];
    }
}
