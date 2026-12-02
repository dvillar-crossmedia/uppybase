/**
 * Visit options for long forms: when the server rejects the input, stay where the person was
 * and bring the first rejected field into view instead of jumping back to the top.
 */
export const keepErrorsInView = {
    preserveScroll: 'errors' as const,
    onError: () => {
        requestAnimationFrame(() => {
            const field = document.querySelector<HTMLElement>('[aria-invalid="true"]');

            field?.scrollIntoView({ block: 'center', behavior: 'smooth' });
            field?.focus({ preventScroll: true });
        });
    },
};
