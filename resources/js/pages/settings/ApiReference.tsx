import { Head, Link } from '@inertiajs/react';
import { ArrowLeft, FileJson } from 'lucide-react';
import { Fragment, useState, type ReactNode } from 'react';

import { CopyField } from '@/components/copy-field';
import { Segmented } from '@/components/segmented';
import { AppLayout } from '@/layouts/app-layout';
import { t } from '@/lib/i18n';
import { cn } from '@/lib/utils';

interface Schema {
    $ref?: string;
    type?: string | string[];
    const?: unknown;
    enum?: unknown[];
    format?: string;
    items?: Schema;
    properties?: Record<string, Schema>;
    required?: string[];
    oneOf?: Schema[];
    allOf?: Schema[];
    description?: string;
    default?: unknown;
    minimum?: number;
    maximum?: number;
    minLength?: number;
    maxLength?: number;
    pattern?: string;
    deprecated?: boolean;
}

interface Parameter {
    $ref?: string;
    name: string;
    in: string;
    required?: boolean;
    deprecated?: boolean;
    description?: string;
    schema?: Schema;
}

interface MediaType {
    schema?: Schema;
    example?: unknown;
    examples?: Record<string, { summary?: string; value: unknown }>;
}

interface Body {
    $ref?: string;
    description?: string;
    content?: Record<string, MediaType>;
}

interface Operation {
    operationId: string;
    summary: string;
    description?: string;
    tags: string[];
    security?: unknown[];
    parameters?: Parameter[];
    requestBody?: Body;
    responses: Record<string, Body>;
}

interface Document {
    info: { title: string; version: string; description?: string };
    servers: { url: string }[];
    tags: { name: string; description?: string }[];
    paths: Record<string, Record<string, Operation | Parameter[]>>;
    components: {
        schemas: Record<string, Schema>;
        parameters: Record<string, Parameter>;
        requestBodies: Record<string, Body>;
        responses: Record<string, Body>;
    };
}

interface Endpoint {
    method: string;
    path: string;
    operation: Operation;
    parameters: Parameter[];
}

const METHODS = ['get', 'post', 'put', 'patch', 'delete'];

export default function ApiReference({ document }: { document: Document }) {
    const endpoints = collectEndpoints(document);
    const server = document.servers[0]?.url ?? '';

    return (
        <div className="grid gap-10 md:grid-cols-[13rem_minmax(0,1fr)]">
            <Head title={t('apiKeys.reference.title')} />

            <aside className="hidden md:block">
                <nav className="sticky top-20 grid max-h-[calc(100vh-6rem)] gap-4 overflow-y-auto pb-6 text-sm">
                    <Link
                        href="/settings/api-keys"
                        className="inline-flex items-center gap-1.5 text-muted-foreground hover:text-foreground"
                    >
                        <ArrowLeft className="size-4" /> {t('apiKeys.reference.back')}
                    </Link>
                    <div className="grid gap-1">
                        <span className="text-xs font-medium tracking-wide text-subtle uppercase">
                            {t('apiKeys.reference.contents')}
                        </span>
                        <a href="#introduction" className="text-muted-foreground hover:text-foreground">
                            {t('apiKeys.reference.introduction')}
                        </a>
                        {document.tags.map((tag) => (
                            <a
                                key={tag.name}
                                href={`#${slug(tag.name)}`}
                                className="text-muted-foreground hover:text-foreground"
                            >
                                {tag.name}
                            </a>
                        ))}
                        <a href="#schemas" className="text-muted-foreground hover:text-foreground">
                            {t('apiKeys.reference.schemas')}
                        </a>
                    </div>
                </nav>
            </aside>

            <div className="grid min-w-0 gap-12">
                <header id="introduction" className="grid gap-4">
                    <div className="flex flex-wrap items-start justify-between gap-4">
                        <div>
                            <h1 className="text-2xl font-semibold tracking-tight">{document.info.title}</h1>
                            <p className="mt-1 font-mono text-xs text-muted-foreground">
                                v{document.info.version} · {server}
                            </p>
                        </div>
                        <a
                            href="/api/v1/openapi.json"
                            className="inline-flex items-center gap-1.5 rounded-md border px-3 py-1.5 text-sm font-medium hover:bg-accent"
                        >
                            <FileJson className="size-4" /> {t('apiKeys.reference.download')}
                        </a>
                    </div>
                    {document.info.description && <Prose text={document.info.description} />}
                </header>

                {document.tags.map((tag) => (
                    <section key={tag.name} id={slug(tag.name)} className="grid gap-6">
                        <div className="grid gap-1 border-b pb-3">
                            <h2 className="text-xl font-semibold tracking-tight">{tag.name}</h2>
                            {tag.description && <p className="text-sm text-muted-foreground">{tag.description}</p>}
                        </div>
                        {endpoints
                            .filter((endpoint) => endpoint.operation.tags.includes(tag.name))
                            .map((endpoint) => (
                                <EndpointCard
                                    key={endpoint.operation.operationId}
                                    document={document}
                                    endpoint={endpoint}
                                    server={server}
                                />
                            ))}
                    </section>
                ))}

                <section id="schemas" className="grid gap-6">
                    <h2 className="border-b pb-3 text-xl font-semibold tracking-tight">
                        {t('apiKeys.reference.schemas')}
                    </h2>
                    {Object.entries(document.components.schemas).map(([name, schema]) => (
                        <div key={name} id={`schema-${name}`} className="grid scroll-mt-20 gap-2">
                            <h3 className="font-mono text-sm font-semibold">{name}</h3>
                            {schema.description && <Prose text={schema.description} />}
                            <SchemaView document={document} schema={schema} />
                        </div>
                    ))}
                </section>
            </div>
        </div>
    );
}

ApiReference.layout = (page: ReactNode) => <AppLayout>{page}</AppLayout>;

function EndpointCard({ document, endpoint, server }: { document: Document; endpoint: Endpoint; server: string }) {
    const { method, path, operation, parameters } = endpoint;
    const body = operation.requestBody && resolve<Body>(document, operation.requestBody).content?.['application/json'];

    return (
        <article id={operation.operationId} className="grid scroll-mt-20 gap-4 rounded-xl border bg-card p-5">
            <div className="grid gap-2">
                <div className="flex flex-wrap items-center gap-2">
                    <MethodBadge method={method} />
                    <code className="font-mono text-sm break-all">{path}</code>
                    {operation.security?.length === 0 && (
                        <span className="rounded-full bg-surface-raised px-2 py-0.5 text-xs text-muted-foreground">
                            {t('apiKeys.reference.noKey')}
                        </span>
                    )}
                </div>
                <h3 className="font-semibold">{operation.summary}</h3>
                {operation.description && <Prose text={operation.description} />}
            </div>

            {parameters.length > 0 && (
                <Block title={t('apiKeys.reference.parameters')}>
                    <FieldTable
                        rows={parameters.map((parameter) => ({
                            name: parameter.name,
                            note: parameter.in,
                            required: parameter.required ?? false,
                            deprecated: parameter.deprecated ?? false,
                            schema: parameter.schema ?? {},
                            description: parameter.description,
                        }))}
                        document={document}
                    />
                </Block>
            )}

            {body?.schema && (
                <Block title={t('apiKeys.reference.requestBody')}>
                    <SchemaView document={document} schema={body.schema} />
                </Block>
            )}

            <Block title={t('apiKeys.reference.example')}>
                <Example method={method} path={path} server={server} examples={body?.examples} />
            </Block>

            <Block title={t('apiKeys.reference.responses')}>
                <ul className="grid gap-2 text-sm">
                    {Object.entries(operation.responses).map(([status, response]) => {
                        const resolved = resolve<Body>(document, response);
                        const schema = resolved.content?.['application/json']?.schema;

                        return (
                            <li key={status} className="flex flex-wrap items-baseline gap-x-3 gap-y-1">
                                <span
                                    className={cn(
                                        'font-mono text-xs font-semibold',
                                        status.startsWith('2') ? 'text-status-up' : 'text-status-down',
                                    )}
                                >
                                    {status}
                                </span>
                                <span className="text-muted-foreground">
                                    <Inline text={resolved.description ?? ''} />
                                </span>
                                {schema && <TypeLabel document={document} schema={schema} />}
                            </li>
                        );
                    })}
                </ul>
            </Block>
        </article>
    );
}

function Example({
    method,
    path,
    server,
    examples,
}: {
    method: string;
    path: string;
    server: string;
    examples?: MediaType['examples'];
}) {
    const names = Object.keys(examples ?? {});
    const [selected, setSelected] = useState(names[0]);
    const example = selected ? examples?.[selected] : undefined;

    const lines = [`curl -X ${method.toUpperCase()} ${server}${path}`];
    if (!path.startsWith('/api/push/') && !path.endsWith('/openapi.json')) {
        lines.push('  -H "Authorization: Bearer $UPPYBASE_API_KEY"');
    }
    lines.push('  -H "Accept: application/json"');
    if (example) {
        lines.push('  -H "Content-Type: application/json"');
        lines.push(`  -d '${JSON.stringify(example.value, null, 2).replaceAll("'", "'\\''")}'`);
    }

    return (
        <div className="grid gap-2">
            {names.length > 1 && (
                <Segmented
                    label={t('apiKeys.reference.examples')}
                    value={selected}
                    options={names.map((name) => ({ value: name, label: name }))}
                    onChange={setSelected}
                />
            )}
            {example?.summary && <p className="text-sm text-muted-foreground">{example.summary}</p>}
            <CopyField multiline value={lines.join(' \\\n')} label={t('apiKeys.copyExample')} />
        </div>
    );
}

function SchemaView({ document, schema }: { document: Document; schema: Schema }) {
    const resolved = resolve<Schema>(document, schema);

    if (resolved.oneOf) {
        return (
            <div className="grid gap-2 text-sm">
                <span className="text-muted-foreground">{t('apiKeys.reference.oneOf')}</span>
                <ul className="flex flex-wrap gap-2">
                    {resolved.oneOf.map((variant, index) => (
                        <li key={index}>
                            <TypeLabel document={document} schema={variant} />
                        </li>
                    ))}
                </ul>
            </div>
        );
    }

    const properties = mergedProperties(document, resolved);

    if (Object.keys(properties.fields).length === 0) {
        return <TypeLabel document={document} schema={resolved} />;
    }

    return (
        <FieldTable
            document={document}
            rows={Object.entries(properties.fields).map(([name, field]) => ({
                name,
                required: properties.required.includes(name),
                deprecated: field.deprecated ?? false,
                schema: field,
                description: field.description,
            }))}
        />
    );
}

interface Row {
    name: string;
    note?: string;
    required: boolean;
    deprecated: boolean;
    schema: Schema;
    description?: string;
}

function FieldTable({ document, rows }: { document: Document; rows: Row[] }) {
    return (
        <div className="overflow-x-auto rounded-lg border">
            <table className="w-full text-left text-sm">
                <thead className="bg-surface-raised text-xs text-muted-foreground">
                    <tr>
                        <th className="px-3 py-2 font-medium">{t('apiKeys.reference.field')}</th>
                        <th className="px-3 py-2 font-medium">{t('apiKeys.reference.type')}</th>
                        <th className="px-3 py-2 font-medium">{t('apiKeys.reference.description')}</th>
                    </tr>
                </thead>
                <tbody className="divide-y">
                    {rows.map((row) => (
                        <tr key={`${row.note ?? ''}${row.name}`} className="align-top">
                            <td className="px-3 py-2 whitespace-nowrap">
                                <code className={cn('font-mono text-[13px]', row.deprecated && 'line-through')}>
                                    {row.name}
                                </code>
                                <div className="text-xs text-subtle">
                                    {[row.note, row.required && t('apiKeys.reference.required')]
                                        .filter(Boolean)
                                        .join(' · ')}
                                </div>
                            </td>
                            <td className="px-3 py-2">
                                <TypeLabel document={document} schema={row.schema} />
                            </td>
                            <td className="px-3 py-2 text-muted-foreground">
                                {row.description && <Inline text={row.description} />}
                                <Constraints schema={resolve<Schema>(document, row.schema)} />
                            </td>
                        </tr>
                    ))}
                </tbody>
            </table>
        </div>
    );
}

function TypeLabel({ document, schema }: { document: Document; schema: Schema }): ReactNode {
    if (schema.$ref) {
        const name = schema.$ref.split('/').pop() ?? '';
        const target = resolve<Schema>(document, schema);

        if (!target.properties && !target.oneOf && !target.allOf) {
            return <TypeLabel document={document} schema={target} />;
        }

        return (
            <a href={`#schema-${name}`} className="font-mono text-xs text-brand hover:underline">
                {name}
            </a>
        );
    }

    if (schema.oneOf) {
        return (
            <span className="inline-flex flex-wrap gap-1">
                {schema.oneOf.map((variant, index) => (
                    <Fragment key={index}>
                        {index > 0 && <span className="text-subtle">|</span>}
                        <TypeLabel document={document} schema={variant} />
                    </Fragment>
                ))}
            </span>
        );
    }

    if (schema.allOf) {
        return <TypeLabel document={document} schema={schema.allOf[0] ?? {}} />;
    }

    if (schema.const !== undefined) {
        return <code className="font-mono text-xs">{JSON.stringify(schema.const)}</code>;
    }

    const types = Array.isArray(schema.type) ? schema.type : schema.type ? [schema.type] : [];
    const label = types
        .map((type) => {
            if (type === 'array' && schema.items) {
                return null;
            }

            return schema.format && type !== 'null' ? `${type} (${schema.format})` : type;
        })
        .filter((type): type is string => type !== null);

    return (
        <span className="inline-flex flex-wrap items-center gap-1 font-mono text-xs">
            {types.includes('array') && schema.items && (
                <>
                    <TypeLabel document={document} schema={schema.items} />
                    <span>[]</span>
                </>
            )}
            {label.length > 0 && <span>{label.join(' | ')}</span>}
            {types.length === 0 && !schema.items && <span>any</span>}
        </span>
    );
}

function Constraints({ schema }: { schema: Schema }) {
    const parts: string[] = [];

    if (schema.enum) parts.push(schema.enum.map((value) => String(value)).join(', '));
    if (schema.minimum !== undefined || schema.maximum !== undefined) {
        parts.push(`${schema.minimum ?? '…'}–${schema.maximum ?? '…'}`);
    }
    if (schema.minLength !== undefined) parts.push(`≥ ${schema.minLength} chars`);
    if (schema.maxLength !== undefined) parts.push(`≤ ${schema.maxLength} chars`);
    if (schema.pattern) parts.push(schema.pattern);
    if (schema.default !== undefined) parts.push(`default ${JSON.stringify(schema.default)}`);

    if (parts.length === 0) {
        return null;
    }

    return <div className="mt-1 font-mono text-xs text-subtle">{parts.join(' · ')}</div>;
}

function Block({ title, children }: { title: string; children: ReactNode }) {
    return (
        <div className="grid gap-2">
            <h4 className="text-xs font-medium tracking-wide text-subtle uppercase">{title}</h4>
            {children}
        </div>
    );
}

function MethodBadge({ method }: { method: string }) {
    const colors: Record<string, string> = {
        get: 'bg-brand-soft text-brand',
        post: 'bg-status-up/15 text-status-up',
        put: 'bg-status-degraded/15 text-status-degraded',
        delete: 'bg-status-down/15 text-status-down',
    };

    return (
        <span
            className={cn(
                'rounded px-1.5 py-0.5 font-mono text-xs font-semibold uppercase',
                colors[method] ?? 'bg-surface-raised',
            )}
        >
            {method}
        </span>
    );
}

/** Renders the small Markdown subset the document uses: `##` headings, paragraphs, **bold** and `code`. */
function Prose({ text }: { text: string }) {
    return (
        <div className="grid gap-3 text-sm leading-relaxed text-muted-foreground">
            {text.split(/\n{2,}/).map((block, index) =>
                block.startsWith('## ') ? (
                    <h3 key={index} className="mt-2 text-base font-semibold text-foreground">
                        {block.slice(3)}
                    </h3>
                ) : (
                    <p key={index}>
                        <Inline text={block} />
                    </p>
                ),
            )}
        </div>
    );
}

function Inline({ text }: { text: string }) {
    return (
        <>
            {text.split(/(`[^`]+`|\*\*[^*]+\*\*)/).map((part, index) => {
                if (part.startsWith('`') && part.endsWith('`') && part.length > 1) {
                    return (
                        <code key={index} className="rounded bg-surface-raised px-1 py-0.5 font-mono text-[12px]">
                            {part.slice(1, -1)}
                        </code>
                    );
                }

                if (part.startsWith('**') && part.endsWith('**') && part.length > 3) {
                    return (
                        <strong key={index} className="font-semibold text-foreground">
                            {part.slice(2, -2)}
                        </strong>
                    );
                }

                return <Fragment key={index}>{part}</Fragment>;
            })}
        </>
    );
}

function collectEndpoints(document: Document): Endpoint[] {
    return Object.entries(document.paths).flatMap(([path, item]) => {
        const shared = (item.parameters as Parameter[] | undefined) ?? [];

        return METHODS.filter((method) => method in item).map((method) => {
            const operation = item[method] as Operation;

            return {
                method,
                path,
                operation,
                parameters: [...shared, ...(operation.parameters ?? [])].map((parameter) =>
                    resolve<Parameter>(document, parameter),
                ),
            };
        });
    });
}

function mergedProperties(document: Document, schema: Schema): { fields: Record<string, Schema>; required: string[] } {
    const parts = [...(schema.allOf ?? []).map((part) => resolve<Schema>(document, part)), schema];

    return {
        fields: Object.assign({}, ...parts.map((part) => part.properties ?? {})) as Record<string, Schema>,
        required: parts.flatMap((part) => part.required ?? []),
    };
}

function resolve<T extends { $ref?: string }>(document: Document, value: T): T {
    if (!value.$ref) {
        return value;
    }

    const target = value.$ref
        .replace(/^#\//, '')
        .split('/')
        .reduce<unknown>((node, key) => (node as Record<string, unknown> | undefined)?.[key], document);

    return (target as T | undefined) ?? value;
}

function slug(text: string): string {
    return text.toLowerCase().replace(/[^a-z0-9]+/g, '-');
}
