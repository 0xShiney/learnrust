import { useCallback } from 'react';
import { BouncyAccordion } from '@/components/motion/bouncy-accordion';
import { faqItems } from '@/lib/faq';

export function Faq() {
  // Opening a row changes the page height, which moves every scroll trigger
  // below it. The motion bundle owns those, so it is told rather than imported.
  const onValueChange = useCallback(() => {
    window.setTimeout(() => window.dispatchEvent(new CustomEvent('lab:layout-change')), 700);
  }, []);

  return (
    <div data-faq>
      <BouncyAccordion
        items={faqItems}
        defaultValue="nightly"
        collapsible
        onValueChange={onValueChange}
        classNames={{
          // A plus that opens into a cross, drawn in CSS on top of the
          // component's chevron slot so the vendored source stays untouched.
          chevron: 'lab-faq-plus',
          item: 'border border-[var(--lab-border)] bg-[var(--lab-card)]',
          trigger: 'px-4',
          title: 'text-[14px] font-medium',
          description: 'text-[13px] leading-relaxed',
        }}
      />
    </div>
  );
}
