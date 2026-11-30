import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { describe, expect, it, vi } from 'vitest';
import DialogHost from './tests/DialogHost.svelte';

async function openDialog() {
  const user = userEvent.setup();
  const onclose = vi.fn();
  render(DialogHost, { onclose });
  const trigger = screen.getByRole('button', { name: 'open' });
  await user.click(trigger);
  return { user, onclose, trigger, dialog: await screen.findByRole('dialog') };
}

describe('Dialog', () => {
  it('is a labelled, described modal dialog', async () => {
    const { dialog } = await openDialog();
    expect(dialog).toHaveAttribute('aria-modal', 'true');
    expect(dialog).toHaveAccessibleName('Format drive');
    expect(dialog).toHaveAccessibleDescription('Erases the drive.');
  });

  it('moves focus into the dialog on open', async () => {
    await openDialog();
    await vi.waitFor(() => {
      expect(screen.getByRole('textbox', { name: 'name' })).toHaveFocus();
    });
  });

  it('keeps Tab and Shift+Tab inside the dialog', async () => {
    const { user } = await openDialog();
    const close = screen.getByRole('button', { name: 'Close' });
    const confirm = screen.getByRole('button', { name: 'confirm' });
    await vi.waitFor(() => {
      expect(screen.getByRole('textbox', { name: 'name' })).toHaveFocus();
    });
    await user.tab();
    expect(confirm).toHaveFocus();
    await user.tab();
    expect(close).toHaveFocus();
    await user.tab({ shift: true });
    expect(confirm).toHaveFocus();
  });

  it('closes on Escape and returns focus to the trigger', async () => {
    const { user, onclose, trigger } = await openDialog();
    await user.keyboard('{Escape}');
    expect(onclose).toHaveBeenCalledOnce();
    expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
    expect(trigger).toHaveFocus();
  });

  it('closes from the close button', async () => {
    const { user, onclose } = await openDialog();
    await user.click(screen.getByRole('button', { name: 'Close' }));
    expect(onclose).toHaveBeenCalledOnce();
  });
});
