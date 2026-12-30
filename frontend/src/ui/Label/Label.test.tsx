import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { describe, expect, it, vi } from 'vitest';
import { LabelChip } from './Label';

function mockOverflow(truncated: boolean) {
  const scroll = Object.getOwnPropertyDescriptor(HTMLElement.prototype, 'scrollWidth');
  const client = Object.getOwnPropertyDescriptor(HTMLElement.prototype, 'clientWidth');
  Object.defineProperty(HTMLElement.prototype, 'scrollWidth', {
    configurable: true,
    get: () => (truncated ? 200 : 80),
  });
  Object.defineProperty(HTMLElement.prototype, 'clientWidth', {
    configurable: true,
    get: () => 80,
  });
  return () => {
    const restore = (name: 'scrollWidth' | 'clientWidth', original?: PropertyDescriptor) => {
      if (original) Object.defineProperty(HTMLElement.prototype, name, original);
      else Reflect.deleteProperty(HTMLElement.prototype, name);
    };
    restore('scrollWidth', scroll);
    restore('clientWidth', client);
  };
}

describe('LabelChip', () => {
  it('shows a colour dot and the name', () => {
    const { container } = render(<LabelChip name="Taxes" color="#C0841A" dataId="l1" />);
    expect(screen.getByText('Taxes')).toBeInTheDocument();
    const root = container.querySelector('[data-label="l1"]') as HTMLElement;
    expect(root.style.getPropertyValue('--label-color')).toBe('#C0841A');
    expect(container.querySelector('[data-swatch]')).toHaveAttribute('aria-hidden', 'true');
  });

  it('falls back to a neutral dot without a colour', () => {
    const { container } = render(<LabelChip name="Inbox" dataId="l2" />);
    expect((container.querySelector('[data-label="l2"]') as HTMLElement).style.getPropertyValue('--label-color')).toBe('');
    expect(container.querySelector('[data-swatch]')).not.toBeNull();
  });

  it('shows a count only when above zero', () => {
    const { rerender } = render(<LabelChip name="Taxes" count={3} />);
    expect(screen.getByText('(3)')).toBeInTheDocument();
    rerender(<LabelChip name="Taxes" count={0} />);
    expect(screen.queryByText('(0)')).not.toBeInTheDocument();
  });

  it('is a button when pressable', async () => {
    const onPress = vi.fn();
    render(<LabelChip name="Taxes" onPress={onPress} />);
    await userEvent.click(screen.getByRole('button', { name: 'Taxes' }));
    expect(onPress).toHaveBeenCalled();
  });

  it('removes with a named button', async () => {
    const onRemove = vi.fn();
    render(<LabelChip name="Taxes" onRemove={onRemove} removeLabel="Remove Taxes" />);
    await userEvent.click(screen.getByRole('button', { name: 'Remove Taxes' }));
    expect(onRemove).toHaveBeenCalled();
  });

  it('ignores an invalid colour so the neutral dot shows', () => {
    const { container } = render(<LabelChip name="Odd" color="notacolor" dataId="l3" />);
    expect((container.querySelector('[data-label="l3"]') as HTMLElement).style.getPropertyValue('--label-color')).toBe('');
  });

  it('shows the full name in a tooltip when the name is truncated', async () => {
    const restore = mockOverflow(true);
    try {
      const user = userEvent.setup();
      render(<LabelChip name="A very long label name" />);
      await user.hover(screen.getByText('A very long label name'));
      expect(await screen.findByRole('tooltip')).toHaveTextContent('A very long label name');
    } finally {
      restore();
    }
  });

  it('does not show a tooltip when the name fits', async () => {
    const restore = mockOverflow(false);
    try {
      const user = userEvent.setup();
      render(<LabelChip name="Short" />);
      await user.hover(screen.getByText('Short'));
      expect(screen.queryByRole('tooltip')).not.toBeInTheDocument();
    } finally {
      restore();
    }
  });
});
