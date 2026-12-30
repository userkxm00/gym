import { useState } from 'react';
import { Banknote, Download, Plus, Receipt, Trash2, TrendingDown, TrendingUp, Wallet } from 'lucide-react';
import { api } from '../lib/api';
import { addDaysISO, fmtDate, fmtDateTime, fmtMoney, todayISO } from '../lib/format';
import { useAsync } from '../lib/hooks';
import { useApp } from '../store';
import { Badge, Button, Card, EmptyState, Field, Input, Modal, PageHeader, Select, StatCard } from '../components/ui';
import { QuickPaymentModal } from './Members';

export function PaymentsPage() {
  const { gym, toast, bump } = useApp();
  const currency = gym?.currency ?? 'DZD';
  const [from, setFrom] = useState(addDaysISO(todayISO(), -30));
  const [to, setTo] = useState(todayISO());
  const [payOpen, setPayOpen] = useState(false);
  const [expOpen, setExpOpen] = useState(false);

  const payments = useAsync(() => api.listPayments({ from, to }), [from, to]);
  const expenses = useAsync(() => api.listExpenses(), []);

  const income = (payments.data ?? []).reduce((a, p) => a + p.amount, 0);
  const outcome = (expenses.data ?? []).filter((e) => e.spentAt >= from && e.spentAt <= to).reduce((a, e) => a + e.amount, 0);
  const todayIncome = (payments.data ?? []).filter((p) => p.paidAt.slice(0, 10) === todayISO()).reduce((a, p) => a + p.amount, 0);

  const removeExpense = async (id: string) => {
    if (!window.confirm('حذف هذا المصروف؟')) return;
    await api.deleteExpense(id);
    expenses.reload();
    bump();
    toast('تم الحذف');
  };

  const exportCsv = () => {
    const rows = [['التاريخ', 'العضو', 'المبلغ', 'الطريقة', 'ملاحظة']];
    (payments.data ?? []).forEach((p) => rows.push([p.paidAt, p.memberName ?? '', String(p.amount), p.method, p.note ?? '']));
    const csv = '\uFEFF' + rows.map((r) => r.map((c) => `"${c.replace(/"/g, '""')}"`).join(',')).join('\n');
    const url = URL.createObjectURL(new Blob([csv], { type: 'text/csv;charset=utf-8' }));
    const a = document.createElement('a');
    a.href = url;
    a.download = `payments-${from}_${to}.csv`;
    a.click();
    URL.revokeObjectURL(url);
  };

  return (
    <div className="anim-in">
      <PageHeader
        title="المدفوعات والصندوق"
        subtitle="كل ما دخل وخرج من الصالة"
        actions={
          <>
            <Button icon={<Download size={15} />} onClick={exportCsv}>تصدير CSV</Button>
            <Button icon={<TrendingDown size={15} />} onClick={() => setExpOpen(true)}>مصروف</Button>
            <Button variant="primary" icon={<Plus size={15} />} onClick={() => setPayOpen(true)}>دفعة جديدة</Button>
          </>
        }
      />

      <div className="grid grid-cols-1 gap-3 sm:grid-cols-2 xl:grid-cols-4">
        <StatCard label="مداخيل الفترة" value={fmtMoney(income, currency)} icon={<TrendingUp size={17} />} hint={`${payments.data?.length ?? 0} عملية`} />
        <StatCard label="مداخيل اليوم" value={fmtMoney(todayIncome, currency)} icon={<Wallet size={17} />} tone="sky" />
        <StatCard label="مصاريف الفترة" value={fmtMoney(outcome, currency)} icon={<TrendingDown size={17} />} tone="rose" />
        <StatCard label="الصافي" value={fmtMoney(income - outcome, currency)} icon={<Banknote size={17} />} tone="amber" />
      </div>

      <Card className="mt-3 flex flex-wrap items-end gap-3 p-3">
        <Field label="من" className="w-40"><Input type="date" value={from} onChange={(e) => setFrom(e.target.value)} /></Field>
        <Field label="إلى" className="w-40"><Input type="date" value={to} onChange={(e) => setTo(e.target.value)} /></Field>
        <div className="ms-auto text-[.72rem] text-muted">
          الفترة: {fmtDate(from)} ← {fmtDate(to)}
        </div>
      </Card>

      <div className="mt-3 grid grid-cols-1 gap-3 xl:grid-cols-3">
        <Card className="overflow-hidden xl:col-span-2">
          <div className="flex items-center justify-between border-b border-line px-4 py-3">
            <p className="flex items-center gap-2 text-sm font-semibold"><Receipt size={15} /> سجل المدفوعات</p>
          </div>
          {payments.data?.length ? (
            <div className="max-h-[520px] divide-y divide-line overflow-y-auto">
              {payments.data.map((p) => (
                <div key={p.id} className="flex items-center gap-3 px-4 py-2.5">
                  <span className="grid h-8 w-8 place-items-center rounded-lg bg-panel2 text-[.7rem] font-bold text-muted">
                    {p.method === 'cash' ? 'نقد' : p.method === 'card' ? 'بط' : p.method === 'transfer' ? 'تح' : '—'}
                  </span>
                  <div className="min-w-0 flex-1">
                    <p className="truncate text-[.84rem] font-medium">{p.memberName ?? 'دفعة عامة'}</p>
                    <p className="text-[.68rem] text-muted">{fmtDateTime(p.paidAt)}{p.note ? ` · ${p.note}` : ''}</p>
                  </div>
                  <span className="num font-bold" style={{ color: 'var(--accent)' }}>+{fmtMoney(p.amount, currency)}</span>
                </div>
              ))}
            </div>
          ) : (
            <EmptyState icon={<Receipt size={20} />} title="لا توجد مدفوعات في هذه الفترة" />
          )}
        </Card>

        <Card className="overflow-hidden">
          <div className="flex items-center justify-between border-b border-line px-4 py-3">
            <p className="text-sm font-semibold">المصاريف</p>
            <Badge tone="bad">{expenses.data?.length ?? 0}</Badge>
          </div>
          {expenses.data?.length ? (
            <div className="max-h-[520px] divide-y divide-line overflow-y-auto">
              {expenses.data.map((e) => (
                <div key={e.id} className="flex items-center gap-2 px-4 py-2.5">
                  <div className="min-w-0 flex-1">
                    <p className="truncate text-[.84rem] font-medium">{e.title}</p>
                    <p className="text-[.68rem] text-muted">{fmtDate(e.spentAt)} · {e.category}</p>
                  </div>
                  <span className="num text-[.8rem] font-semibold text-rose-300">−{fmtMoney(e.amount, currency)}</span>
                  <button onClick={() => removeExpense(e.id)} className="text-muted transition hover:text-rose-400"><Trash2 size={14} /></button>
                </div>
              ))}
            </div>
          ) : (
            <EmptyState icon={<Banknote size={20} />} title="لا توجد مصاريف" hint="أضف الإيجار، الكهرباء، الصيانة…" />
          )}
        </Card>
      </div>

      {payOpen && (
        <QuickPaymentModal memberId={null} currency={currency} onClose={() => setPayOpen(false)}
          onDone={() => { setPayOpen(false); payments.reload(); bump(); }} />
      )}

      {expOpen && (
        <ExpenseModal currency={currency} onClose={() => setExpOpen(false)}
          onDone={() => { setExpOpen(false); expenses.reload(); bump(); }} />
      )}
    </div>
  );
}

function ExpenseModal({ currency, onClose, onDone }: { currency: string; onClose: () => void; onDone: () => void }) {
  const { toast } = useApp();
  const [title, setTitle] = useState('');
  const [category, setCategory] = useState('rent');
  const [amount, setAmount] = useState('');
  const [spentAt, setSpentAt] = useState(todayISO());

  const submit = async () => {
    if (!title.trim() || !amount) return toast('أكمل الحقول', 'error');
    await api.addExpense({ title: title.trim(), category, amount: Number(amount), spentAt });
    toast('تم تسجيل المصروف');
    onDone();
  };

  return (
    <Modal open onClose={onClose} title="مصروف جديد" subtitle={`بالعملة ${currency}`}
      footer={<><Button onClick={onClose}>إلغاء</Button><Button variant="primary" onClick={submit}>تسجيل</Button></>}>
      <div className="space-y-3">
        <Field label="البيان"><Input value={title} onChange={(e) => setTitle(e.target.value)} placeholder="إيجار القاعة" /></Field>
        <div className="grid grid-cols-2 gap-3">
          <Field label="النوع">
            <Select value={category} onChange={(e) => setCategory(e.target.value)}>
              <option value="rent">إيجار</option>
              <option value="utilities">كهرباء/ماء</option>
              <option value="salaries">رواتب</option>
              <option value="maintenance">صيانة</option>
              <option value="equipment">تجهيزات</option>
              <option value="marketing">تسويق</option>
              <option value="general">أخرى</option>
            </Select>
          </Field>
          <Field label="المبلغ"><Input type="number" min={0} value={amount} onChange={(e) => setAmount(e.target.value)} /></Field>
        </div>
        <Field label="التاريخ"><Input type="date" value={spentAt} onChange={(e) => setSpentAt(e.target.value)} /></Field>
      </div>
    </Modal>
  );
}
