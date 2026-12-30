import { useState } from 'react';
import { Clock, Layers, Pencil, Plus, Tag, Trash2 } from 'lucide-react';
import { api } from '../lib/api';
import { fmtMoney } from '../lib/format';
import { useAsync } from '../lib/hooks';
import { useApp } from '../store';
import type { Plan } from '../types';
import { Badge, Button, Card, Field, Input, Modal, PageHeader, Select, Textarea } from '../components/ui';

const COLORS = ['#10b981', '#3b82f6', '#8b5cf6', '#f97316', '#ef4444', '#eab308', '#14b8a6', '#ec4899'];

export function PlansPage() {
  const { gym, toast, bump } = useApp();
  const currency = gym?.currency ?? 'DZD';
  const plans = useAsync(() => api.listPlans(), []);
  const [editing, setEditing] = useState<Partial<Plan> | null>(null);

  const remove = async (p: Plan) => {
    if (!window.confirm(`حذف العرض «${p.name}»؟`)) return;
    await api.deletePlan(p.id);
    toast('تم حذف العرض');
    plans.reload();
    bump();
  };

  return (
    <div className="anim-in">
      <PageHeader
        title="العروض والأسعار"
        subtitle="أنشئ عروضًا زمنية أو بعدد الحصص — الأسعار تُستخدم مباشرة عند التجديد"
        actions={<Button variant="primary" icon={<Plus size={15} />} onClick={() => setEditing({})}>عرض جديد</Button>}
      />

      <div className="grid grid-cols-1 gap-3 sm:grid-cols-2 xl:grid-cols-3">
        {(plans.data ?? []).map((p) => (
          <Card key={p.id} hover className="relative overflow-hidden p-5">
            <div className="absolute inset-x-0 top-0 h-1" style={{ background: p.color }} />
            <div className="flex items-start justify-between gap-2">
              <div>
                <p className="font-bold">{p.name}</p>
                <p className="mt-0.5 flex items-center gap-1 text-[.7rem] text-muted">
                  {p.kind === 'time' ? <Clock size={11} /> : <Layers size={11} />}
                  {p.kind === 'time' ? `${p.durationDays} يوم` : `${p.sessions} حصة`}
                </p>
              </div>
              {!p.active && <Badge>متوقف</Badge>}
            </div>
            <p className="num mt-3 text-2xl font-extrabold" style={{ color: p.color }}>{fmtMoney(p.price, currency)}</p>
            {p.description && <p className="mt-1.5 text-[.76rem] leading-relaxed text-muted">{p.description}</p>}
            <div className="mt-4 flex gap-1.5">
              <Button size="sm" icon={<Pencil size={13} />} onClick={() => setEditing(p)}>تعديل</Button>
              <Button size="sm" variant="danger" icon={<Trash2 size={13} />} onClick={() => remove(p)}>حذف</Button>
            </div>
          </Card>
        ))}
        {(plans.data ?? []).length === 0 && (
          <Card className="col-span-full p-10 text-center text-sm text-muted">
            <Tag size={20} className="mx-auto mb-2 opacity-60" />
            لا توجد عروض بعد — أضف أول عرض سعري.
          </Card>
        )}
      </div>

      {editing && (
        <PlanForm
          initial={editing}
          currency={currency}
          onClose={() => setEditing(null)}
          onSaved={() => { setEditing(null); plans.reload(); bump(); }}
        />
      )}
    </div>
  );
}

function PlanForm({ initial, currency, onClose, onSaved }: {
  initial: Partial<Plan>; currency: string; onClose: () => void; onSaved: () => void;
}) {
  const { toast } = useApp();
  const [form, setForm] = useState<Partial<Plan>>({
    id: initial.id,
    name: initial.name ?? '',
    kind: initial.kind ?? 'time',
    durationDays: initial.durationDays ?? 30,
    sessions: initial.sessions ?? 0,
    price: initial.price ?? 0,
    description: initial.description ?? '',
    color: initial.color ?? COLORS[0],
    active: initial.active ?? true,
    sort: initial.sort ?? 99,
  });

  const submit = async () => {
    if (!form.name?.trim()) return toast('اكتب اسم العرض', 'error');
    await api.savePlan({
      id: form.id, name: form.name.trim(), kind: form.kind, durationDays: Number(form.durationDays),
      sessions: Number(form.sessions), price: Number(form.price), description: form.description ?? null,
      color: form.color, active: form.active, sort: Number(form.sort),
    });
    toast(initial.id ? 'تم تحديث العرض' : 'تمت إضافة العرض');
    onSaved();
  };

  return (
    <Modal open onClose={onClose} title={initial.id ? 'تعديل العرض' : 'عرض جديد'}
      footer={<><Button onClick={onClose}>إلغاء</Button><Button variant="primary" onClick={submit}>حفظ</Button></>}>
      <div className="grid grid-cols-1 gap-3 sm:grid-cols-2">
        <Field label="اسم العرض" className="sm:col-span-2">
          <Input value={form.name ?? ''} onChange={(e) => setForm({ ...form, name: e.target.value })} placeholder="شهري / 3 أشهر / 10 حصص" />
        </Field>
        <Field label="النوع">
          <Select value={form.kind} onChange={(e) => setForm({ ...form, kind: e.target.value as Plan['kind'] })}>
            <option value="time">مدة زمنية</option>
            <option value="sessions">عدد حصص</option>
          </Select>
        </Field>
        {form.kind === 'time' ? (
          <Field label="المدة (أيام)">
            <Input type="number" min={1} value={form.durationDays ?? 30} onChange={(e) => setForm({ ...form, durationDays: Number(e.target.value) })} />
          </Field>
        ) : (
          <Field label="عدد الحصص">
            <Input type="number" min={1} value={form.sessions ?? 10} onChange={(e) => setForm({ ...form, sessions: Number(e.target.value) })} />
          </Field>
        )}
        <Field label={`السعر (${currency})`}>
          <Input type="number" min={0} value={form.price ?? 0} onChange={(e) => setForm({ ...form, price: Number(e.target.value) })} />
        </Field>
        <Field label="اللون">
          <div className="flex flex-wrap gap-1.5">
            {COLORS.map((c) => (
              <button key={c} type="button" onClick={() => setForm({ ...form, color: c })}
                className="h-7 w-7 rounded-lg border-2 transition"
                style={{ background: c, borderColor: form.color === c ? 'var(--text)' : 'transparent' }} />
            ))}
          </div>
        </Field>
        <Field label="الوصف" className="sm:col-span-2">
          <Textarea rows={2} value={form.description ?? ''} onChange={(e) => setForm({ ...form, description: e.target.value })} />
        </Field>
      </div>
    </Modal>
  );
}
