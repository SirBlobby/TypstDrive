const PANDOC_EXTENSIONS: Record<string, string> = { latex: 'tex', markdown: 'md' };

export type ExportSource = { text?: string; files?: Record<string, string>; document_id?: string; project_id?: string };

export function downloadBlob(blob: Blob, fileName: string) {
    const url = URL.createObjectURL(blob);
    const link = document.createElement('a');
    link.href = url;
    link.download = fileName;
    document.body.appendChild(link);
    link.click();
    link.remove();
    URL.revokeObjectURL(url);
}

async function requestExport(path: string, source: ExportSource) {
    const res = await fetch(path, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(source)
    });
    if (!res.ok) throw new Error((await res.text()) || 'Export failed');
    return res.blob();
}

export async function printPdf(source: ExportSource) {
    try {
        const frame = document.createElement('iframe');
        Object.assign(frame.style, { position: 'fixed', right: '0', bottom: '0', width: '0', height: '0', border: '0' });
        frame.src = URL.createObjectURL(await requestExport('/api/export/pdf', source));
        frame.onload = () => setTimeout(() => frame.contentWindow?.print(), 100);
        document.body.appendChild(frame);
    } catch (error) {
        console.error('Print failed:', error);
        alert('Failed to print');
    }
}

export async function exportWithPandoc(format: string, source: ExportSource, fileName: string) {
    try {
        const blob = await requestExport(`/api/export/pandoc/${format}`, source);
        downloadBlob(blob, `${fileName}.${PANDOC_EXTENSIONS[format] ?? format}`);
    } catch (error) {
        console.error(error);
        alert(`Failed to export as ${format}`);
    }
}
