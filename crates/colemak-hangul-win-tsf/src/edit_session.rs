use std::cell::RefCell;
use std::mem::ManuallyDrop;
use std::rc::Rc;

use windows::Win32::UI::TextServices::{
    INSERT_TEXT_AT_SELECTION_FLAGS, ITfCompositionSink, ITfContext, ITfContextComposition,
    ITfEditSession, ITfEditSession_Impl, ITfInsertAtSelection, ITfRange, TF_AE_NONE, TF_ANCHOR_END,
    TF_IAS_QUERYONLY, TF_SELECTION, TF_SELECTIONSTYLE,
};
use windows_core::{Interface, Result, implement};

use crate::display_attr::{apply_display_attribute, clear_display_attribute};
use crate::text_service::CompositionSlot;

#[implement(ITfEditSession)]
pub struct CommitAndComposeEditSession {
    context: ITfContext,
    composition_sink: ITfCompositionSink,
    composition_slot: Rc<RefCell<CompositionSlot>>,
    display_attr_atom: Option<u32>,
    committed: String,
    composing: Option<char>,
}

impl CommitAndComposeEditSession {
    pub fn new(
        context: ITfContext,
        composition_sink: ITfCompositionSink,
        composition_slot: Rc<RefCell<CompositionSlot>>,
        display_attr_atom: Option<u32>,
        committed: String,
        composing: Option<char>,
    ) -> Self {
        Self {
            context,
            composition_sink,
            composition_slot,
            display_attr_atom,
            committed,
            composing,
        }
    }
}

unsafe fn set_caret_end(context: &ITfContext, ec: u32, range: &ITfRange) -> Result<()> {
    unsafe {
        let sel_range = range.Clone()?;
        sel_range.Collapse(ec, TF_ANCHOR_END)?;
        let mut sel = TF_SELECTION {
            range: ManuallyDrop::new(Some(sel_range)),
            style: TF_SELECTIONSTYLE {
                ase: TF_AE_NONE,
                fInterimChar: false.into(),
            },
        };
        let res = context.SetSelection(ec, std::slice::from_ref(&sel));
        // Always release the COM range handle wrapped in ManuallyDrop.
        ManuallyDrop::drop(&mut sel.range);
        res
    }
}

/// Marks the active 1-character Hangul syllable as an interim character selection so
/// RichEdit / CUAS hosts (e.g. KakaoTalk) update final consonants (받침) in place.
unsafe fn set_interim_selection(context: &ITfContext, ec: u32, range: &ITfRange) -> Result<()> {
    unsafe {
        let sel_range = range.Clone()?;
        let mut sel = TF_SELECTION {
            range: ManuallyDrop::new(Some(sel_range)),
            style: TF_SELECTIONSTYLE {
                ase: TF_AE_NONE,
                fInterimChar: true.into(),
            },
        };
        let res = context.SetSelection(ec, std::slice::from_ref(&sel));
        // Always release the COM range handle wrapped in ManuallyDrop.
        ManuallyDrop::drop(&mut sel.range);
        res
    }
}

impl ITfEditSession_Impl for CommitAndComposeEditSession_Impl {
    fn DoEditSession(&self, ec: u32) -> Result<()> {
        let mut active = self.composition_slot.borrow().0.clone();

        if !self.committed.is_empty() {
            let committed_utf16: Vec<u16> = self.committed.encode_utf16().collect();
            if let Some(comp) = active.take() {
                let range = unsafe { comp.GetRange()? };
                unsafe {
                    range.SetText(ec, 0, &committed_utf16)?;
                    clear_display_attribute(&self.context, ec, &range);
                    comp.EndComposition(ec)?;
                    set_caret_end(&self.context, ec, &range)?;
                }
            } else {
                let insert: ITfInsertAtSelection = self.context.cast()?;
                let range = unsafe {
                    insert.InsertTextAtSelection(
                        ec,
                        INSERT_TEXT_AT_SELECTION_FLAGS(0),
                        &committed_utf16,
                    )?
                };
                unsafe { set_caret_end(&self.context, ec, &range)? };
            }
        }

        if let Some(comp_ch) = self.composing {
            let mut buf = [0u16; 2];
            let comp_utf16 = comp_ch.encode_utf16(&mut buf);
            let comp = if let Some(existing) = active.take() {
                let range = unsafe { existing.GetRange()? };
                unsafe {
                    range.SetText(ec, 0, comp_utf16)?;
                    apply_display_attribute(&self.context, ec, &range, self.display_attr_atom);
                    set_interim_selection(&self.context, ec, &range)?;
                }
                existing
            } else {
                let insert: ITfInsertAtSelection = self.context.cast()?;
                let range = unsafe { insert.InsertTextAtSelection(ec, TF_IAS_QUERYONLY, &[])? };
                let ctx_comp: ITfContextComposition = self.context.cast()?;
                let new_comp =
                    unsafe { ctx_comp.StartComposition(ec, &range, &self.composition_sink)? };
                let comp_range = unsafe { new_comp.GetRange()? };
                unsafe {
                    comp_range.SetText(ec, 0, comp_utf16)?;
                    apply_display_attribute(&self.context, ec, &comp_range, self.display_attr_atom);
                    set_interim_selection(&self.context, ec, &comp_range)?;
                }
                new_comp
            };
            self.composition_slot.borrow_mut().0 = Some(comp);
        } else if let Some(existing) = active.take() {
            let range = unsafe { existing.GetRange()? };
            unsafe {
                range.SetText(ec, 0, &[])?;
                clear_display_attribute(&self.context, ec, &range);
                existing.EndComposition(ec)?;
                set_caret_end(&self.context, ec, &range)?;
            }
            self.composition_slot.borrow_mut().0 = None;
        } else {
            self.composition_slot.borrow_mut().0 = None;
        }

        Ok(())
    }
}
