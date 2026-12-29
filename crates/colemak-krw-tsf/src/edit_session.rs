use std::cell::RefCell;
use std::rc::Rc;

use windows::Win32::UI::TextServices::{
    INSERT_TEXT_AT_SELECTION_FLAGS, ITfCompositionSink, ITfContext, ITfContextComposition,
    ITfEditSession, ITfEditSession_Impl, ITfInsertAtSelection, TF_AE_NONE, TF_ANCHOR_END,
    TF_IAS_QUERYONLY, TF_SELECTION, TF_SELECTIONSTYLE,
};
use windows_core::{Interface, Result, implement};

use crate::text_service::CompositionSlot;

#[implement(ITfEditSession)]
pub struct CommitAndComposeEditSession {
    context: ITfContext,
    composition_sink: ITfCompositionSink,
    composition_slot: Rc<RefCell<CompositionSlot>>,
    committed: String,
    composing: Option<char>,
}

impl CommitAndComposeEditSession {
    pub fn new(
        context: ITfContext,
        composition_sink: ITfCompositionSink,
        composition_slot: Rc<RefCell<CompositionSlot>>,
        committed: String,
        composing: Option<char>,
    ) -> Self {
        Self {
            context,
            composition_sink,
            composition_slot,
            committed,
            composing,
        }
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
                    comp.EndComposition(ec)?;
                    range.Collapse(ec, TF_ANCHOR_END)?;
                    let sel = TF_SELECTION {
                        range: std::mem::ManuallyDrop::new(Some(range)),
                        style: TF_SELECTIONSTYLE {
                            ase: TF_AE_NONE,
                            fInterimChar: false.into(),
                        },
                    };
                    self.context.SetSelection(ec, &[sel])?;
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
                unsafe {
                    range.Collapse(ec, TF_ANCHOR_END)?;
                    let sel = TF_SELECTION {
                        range: std::mem::ManuallyDrop::new(Some(range)),
                        style: TF_SELECTIONSTYLE {
                            ase: TF_AE_NONE,
                            fInterimChar: false.into(),
                        },
                    };
                    self.context.SetSelection(ec, &[sel])?;
                }
            }
        }

        if let Some(comp_ch) = self.composing {
            let mut buf = [0u16; 2];
            let comp_utf16 = comp_ch.encode_utf16(&mut buf);
            let comp = if let Some(existing) = active.take() {
                let range = unsafe { existing.GetRange()? };
                unsafe { range.SetText(ec, 0, comp_utf16)? };
                existing
            } else {
                let insert: ITfInsertAtSelection = self.context.cast()?;
                let range = unsafe {
                    insert.InsertTextAtSelection(ec, TF_IAS_QUERYONLY, &[])?
                };
                let ctx_comp: ITfContextComposition = self.context.cast()?;
                let new_comp = unsafe {
                    ctx_comp.StartComposition(ec, &range, &self.composition_sink)?
                };
                let comp_range = unsafe { new_comp.GetRange()? };
                unsafe { comp_range.SetText(ec, 0, comp_utf16)? };
                new_comp
            };
            self.composition_slot.borrow_mut().0 = Some(comp);
        } else if let Some(existing) = active.take() {
            let range = unsafe { existing.GetRange()? };
            unsafe {
                range.SetText(ec, 0, &[])?;
                existing.EndComposition(ec)?;
            }
            self.composition_slot.borrow_mut().0 = None;
        } else {
            self.composition_slot.borrow_mut().0 = None;
        }

        Ok(())
    }
}
