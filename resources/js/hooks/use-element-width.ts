import { useLayoutEffect, useRef, useState } from 'react';

/** Tracks an element's width so SVG charts can draw at real pixel size and stay crisp. */
export function useElementWidth<T extends HTMLElement>() {
    const ref = useRef<T>(null);
    const [width, setWidth] = useState(0);

    // Measuring before the first paint means the chart is there from the first frame instead of popping in.
    useLayoutEffect(() => {
        const element = ref.current;

        if (!element) {
            return;
        }

        setWidth(element.getBoundingClientRect().width);

        const observer = new ResizeObserver(([entry]) => setWidth(entry.contentRect.width));
        observer.observe(element);

        return () => observer.disconnect();
    }, []);

    return [ref, width] as const;
}
