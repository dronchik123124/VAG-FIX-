import { render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { describe, expect, it, vi } from 'vitest';
import Select from './Select.svelte';

const options = [
  { value: 'en', label: 'English' },
  { value: 'uk', label: 'Українська' }
];

describe('Select', () => {
  it('is a combobox named by its label', () => {
    render(Select, { options, value: 'en', label: 'Language' });
    const select = screen.getByRole('combobox', { name: 'Language' });
    expect(select).toHaveValue('en');
    expect(screen.getAllByRole('option')).toHaveLength(2);
  });

  it('describes itself with hint and error', () => {
    render(Select, { options, value: 'en', label: 'Language', hint: 'Hint.', error: 'Error.' });
    const select = screen.getByRole('combobox', { name: 'Language' });
    expect(select).toHaveAccessibleDescription('Error. Hint.');
    expect(select).toHaveAttribute('aria-invalid', 'true');
  });

  it('reports the chosen value from the keyboard', async () => {
    const user = userEvent.setup();
    const onchange = vi.fn();
    render(Select, { options, value: 'en', label: 'Language', onchange });
    const select = screen.getByRole('combobox', { name: 'Language' });
    await user.tab();
    expect(select).toHaveFocus();
    await user.selectOptions(select, 'uk');
    expect(onchange).toHaveBeenCalledWith('uk');
    expect(select).toHaveValue('uk');
  });

  it('can be disabled', () => {
    render(Select, { options, value: 'en', label: 'Language', disabled: true });
    expect(screen.getByRole('combobox', { name: 'Language' })).toBeDisabled();
  });
});
