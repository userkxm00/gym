import { useState } from 'react';
import { Megaphone, Pencil, Pin, Plus, Trash2 } from 'lucide-react';
import { api } from '../lib/api';
import { fmtDate } from '../lib/format';
import { useAsync } from '../lib/hooks';
import { useApp } from '../store';
import type { Announcement } from '../types';
import { Badge, Button, Card, EmptyState, Field, Input, Modal, PageHeader, Switch, Textarea } from '../components/ui';

export function AnnouncementsPage() {
  const { gym, toast, bump } = useApp();
  const list = useAsync(() => api.listAnnouncements(), []);
  const [editing, setEditing] = useState<Partial<Announcement> | null>(null);

  const remove = async (id: string) => {
    if (!window.confirm('حذف الإعلان؟')) return;
    await api.deleteAnnouncement(id);
    list.reload(); bump(); toast('تم الحذف');
  };

  const togglePublish = async (a: Announcement) => {
    await api.saveAnnouncement({ ...a, published: !a.published });
    list.reload(); bump();
  };

  return (
    <div className="anim-in">
      <PageHeader title="إعلانات الموقع" subtitle="تظهر لزبائنك مباشرة في الموقع العام"
        actions={<Button variant="primary" icon={<Plus size={15} />} onClick={() => setEditing({})}>إعلان جديد</Button>} />

      <div className="grid grid-cols-1 gap-3 xl:grid-cols-3">
        <div className="space-y-3 xl:col-span-2">
          {(list.data ?? []).map((a) => (
            <Card key={a.id} className="p-4">
              <div className="flex items-start gap-3">
                <span className="grid h-9 w-9 shrink-0 place-items-center rounded-xl bg-panel2 text-muted"><Megaphone size={16} /></span>
                <div className="min-w-0 flex-1">
                  <div className="flex flex-wrap items-center gap-2">
                    <p className="font-semibold">{a.title}</p>
                    {a.pinned && <Badge tone="accent"><Pin size={10} /> مثبّت</Badge>}
                    {!a.published && <Badge>مسودة</Badge>}
                  </div>
                  <p className="mt-1 whitespace-pre-line text-[.8rem] leading-relaxed text-muted">{a.body}</p>
                  <p className="mt-2 text-[.68rem] text-muted">{fmtDate(a.createdAt)}</p>
                </div>
                <div className="flex flex-col gap-1">
                  <Button size="sm" icon={<Pencil size={12} />} onClick={() => setEditing(a)}>تعديل</Button>
                  <Button size="sm" onClick={() => togglePublish(a)}>{a.published ? 'إخفاء' : 'نشر'}</Button>
                  <Button size="sm" variant="danger" icon={<Trash2 size={12} />} onClick={() => remove(a.id)}>حذف</Button>
                </div>
              </div>
            </Card>
          ))}
          {!list.data?.length && (
            <Card><EmptyState icon={<Megaphone size={20} />} title="لا توجد إعلانات" hint="أضف عرضًا أو خبرًا ليظهر في موقع الزبائن." /></Card>
          )}
        </div>

        <Card className="h-fit p-4">
          <p className="text-sm font-semibold">كيف يراها الزبون؟</p>
          <p className="mt-1 text-[.74rem] leading-relaxed text-muted">
            تظهر الإعلانات المنشورة في صفحة <span className="font-mono text-ink">{gym?.slug}</span> أسفل حالة النادي،
            مرتبة حسب التثبيت ثم الأحدث.
          </p>
          <div className="mt-3 space-y-2 rounded-xl border border-line bg-panel2 p-3">
            {(list.data ?? []).filter((a) => a.published).slice(0, 3).map((a) => (
              <div key={a.id} className="rounded-lg border border-line bg-panel p-2.5">
                <p className="text-[.78rem] font-semibold">{a.title}</p>
                <p className="mt-0.5 line-clamp-2 text-[.7rem] text-muted">{a.body}</p>
              </div>
            ))}
            {!(list.data ?? []).some((a) => a.published) && (
              <p className="py-4 text-center text-[.72rem] text-muted">لا شيء منشور بعد</p>
            )}
          </div>
        </Card>
      </div>

      {editing && (
        <AnnouncementForm
          initial={editing}
          onClose={() => setEditing(null)}
          onSaved={() => { setEditing(null); list.reload(); bump(); }}
        />
      )}
    </div>
  );
}

function AnnouncementForm({ initial, onClose, onSaved }: {
  initial: Partial<Announcement>; onClose: () => void; onSaved: () => void;
}) {
  const { toast } = useApp();
  const [form, setForm] = useState<Partial<Announcement>>({
    id: initial.id, title: initial.title ?? '', body: initial.body ?? '',
    pinned: initial.pinned ?? false, published: initial.published ?? true,
  });

  const submit = async () => {
    if (!form.title?.trim()) return toast('اكتب عنوانًا', 'error');
    await api.saveAnnouncement({
      id: form.id, title: form.title.trim(), body: form.body ?? '',
      pinned: form.pinned, published: form.published,
    });
    toast('تم الحفظ');
    onSaved();
  };

  return (
    <Modal open onClose={onClose} title={initial.id ? 'تعديل إعلان' : 'إعلان جديد'}
      footer={<><Button onClick={onClose}>إلغاء</Button><Button variant="primary" onClick={submit}>حفظ</Button></>}>
      <div className="space-y-3">
        <Field label="العنوان"><Input value={form.title ?? ''} onChange={(e) => setForm({ ...form, title: e.target.value })} placeholder="عرض خاص بمناسبة…" /></Field>
        <Field label="النص"><Textarea rows={4} value={form.body ?? ''} onChange={(e) => setForm({ ...form, body: e.target.value })} /></Field>
        <div className="flex flex-wrap items-center gap-5 pt-1">
          <label className="flex items-center gap-2 text-[.8rem]"><Switch checked={!!form.pinned} onChange={(v) => setForm({ ...form, pinned: v })} /> تثبيت في الأعلى</label>
          <label className="flex items-center gap-2 text-[.8rem]"><Switch checked={!!form.published} onChange={(v) => setForm({ ...form, published: v })} /> منشور</label>
        </div>
      </div>
    </Modal>
  );
}
