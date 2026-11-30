import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { describe, expect, it, vi } from 'vitest';
import Switch from './Switch.svelte';

describe('Switch', () => {
  it('is a switch named by its label', () => {
    render(Switch, { label: 'Verify after writing' });
    const control = screen.getByRole('switch', { name: 'Verify after writing' });
    expect(control).toHaveAttribute('aria-checked', 'false');
  });

  it('toggles with click, Space and Enter', async () => {
    const user = userEvent.setup();
    const onchange = vi.fn();
    render(Switch, { label: 'Verify', onchange });
    const control = screen.getByRole('switch', { name: 'Verify' });

    await user.click(control);
    expect(control).toHaveAttribute('aria-checked', 'true');

    await user.keyboard(' ');
    expect(control).toHaveAttribute('aria-checked', 'false');

    await user.keyboard('{Enter}');
    expect(control).toHaveAttribute('aria-checked', 'true');
    expect(onchange.mock.calls).toEqual([[true], [false], [true]]);
  });

  it('toggles when the label is clicked', async () => {
    const user = userEvent.setup();
    render(Switch, { label: 'Verify', checked: true });
    await user.click(screen.getByText('Verify'));
    expect(screen.getByRole('switch', { name: 'Verify' })).toHaveAttribute('aria-checked', 'false');
  });

  it('does not toggle when disabled', async () => {
    const user = userEvent.setup();
    const onchange = vi.fn();
    render(Switch, { label: 'Verify', disabled: true, onchange });
    const control = screen.getByRole('switch', { name: 'Verify' });
    expect(control).toBeDisabled();
    await user.click(control);
    await user.click(screen.getByText('Verify'));
    expect(control).toHaveAttribute('aria-checked', 'false');
    expect(onchange).not.toHaveBeenCalled();
  });
});
