//! tcl
//!

use std::os::raw::{c_void, c_char, c_int, c_longlong, c_double}; // i8 i32 i64
use std::os::raw::c_uchar;
use core::marker::{PhantomData, PhantomPinned};

/// TCL_OK
pub const TCL_OK: c_int = 0;
/// TCL_ERROR
pub const TCL_ERROR: c_int = 1;

/// TCL_EVAL_GLOBAL
pub const TCL_EVAL_GLOBAL: c_int = 0x020000;

/// TclSize (name changed typedef): now only use c_int
pub type TclSize = c_int;

/// ptr for Tcl_FreeProc (name changed typedef: obsoleted with Tcl_SetResult)
pub type TclFreeProc = unsafe extern "C" fn(p: *const c_char);

/// fake Tcl_Interp
#[repr(C)]
pub struct Tcl_Interp {
  _data: (),
  _marker: PhantomData<(*mut u8, PhantomPinned)> // !Send / !Sync / !Unpin
}
// pub struct Tcl_Interp {_private: [u8; 0]}

/// fake Tcl_Obj
#[repr(C)]
pub struct Tcl_Obj {
  _data: (),
  _marker: PhantomData<(*mut u8, PhantomPinned)> // !Send / !Sync / !Unpin
}
// pub struct Tcl_Obj {_private: [u8; 0]}

/// fake Tcl_DictSearch
#[repr(C)]
pub struct Tcl_DictSearch {
  _data: (),
  _marker: PhantomData<(*mut u8, PhantomPinned)> // !Send / !Sync / !Unpin
}
// pub struct Tcl_DictSearch {_private: [u8; 0]}

/// fake Tcl_Command
#[repr(C)]
pub struct Tcl_Command {
  _data: (),
  _marker: PhantomData<(*mut u8, PhantomPinned)> // !Send / !Sync / !Unpin
}
// pub struct Tcl_Command {_private: [u8; 0]}

/// TclCommand (name changed typedef)
/// Token for Tcl_GetCommandInfo / Tcl_DeleteCommandFromToken
pub type TclCommand = *mut Tcl_Command; // *mut c_void

/// ptr for del command func (name changed typedef)
pub type TclCmdDeleteProc = unsafe extern "C" fn(client_data: *mut c_void);

/// ptr for obj command func (name changed typedef)
pub type TclObjCmdProc = unsafe extern "C" fn(
  client_data: *mut c_void, interp: *mut Tcl_Interp,
  objc: c_int, objv: *const *mut Tcl_Obj) -> c_int;

/// fake decr_ref_count
#[inline]
pub fn decr_ref_count(obj_ptr: *mut Tcl_Obj) -> () {
  let mp = ref_count_mut(obj_ptr);
  *mp -= 1;
  if *mp <= 0 {
unsafe {
    TclFreeObj(obj_ptr);
}
  }
}

/// fake incr_ref_count
#[inline]
pub fn incr_ref_count(obj_ptr: *mut Tcl_Obj) -> () {
  *ref_count_mut(obj_ptr) += 1;
}

/// fake is_shared (now use mutable: create immutable version when share it)
#[inline]
pub fn is_shared(obj_ptr: *mut Tcl_Obj) -> bool {
  *ref_count_mut(obj_ptr) > 1
}

/// fake ref_count_mut // ** now only for tcl8.6 count: 32bit (tcl9.0 64bit)
#[inline]
pub fn ref_count_mut<'a>(obj_ptr: *mut Tcl_Obj) -> &'a mut i32 {
unsafe {
  &mut std::slice::from_raw_parts_mut(obj_ptr as *mut i32, 1)[0]
}
}

// build.rs: append libs to linker
//  tcl86t or tclstub86 (or tcl86)
//  tk86t or tkstub86 (or tk86)
unsafe extern "C" {
  /// Tcl_DeleteCommand
  pub fn Tcl_DeleteCommand(interp: *mut Tcl_Interp,
    cmd_name: *const c_char) -> c_int;
  /// Tcl_CreateObjCommand (return not NULL in most cases)
  pub fn Tcl_CreateObjCommand(interp: *mut Tcl_Interp,
    cmd_name: *const c_char, proc: TclObjCmdProc,
    client_data: *mut c_void, delete_proc: Option<TclCmdDeleteProc>) ->
    TclCommand;
/*
  /// Tcl_InitStubs: in tclstub86
  pub fn Tcl_InitStubs(interp: *mut Tcl_Interp,
    version: *const c_char, exact: c_int) -> *const c_char;
  /// Tk_InitStubs: in tkstub86
  pub fn Tk_InitStubs(interp: *mut Tcl_Interp,
    version: *const c_char, exact: c_int) -> *const c_char;
*/
  /// Tcl_PkgProvide
  pub fn Tcl_PkgProvide(interp: *mut Tcl_Interp,
    pkg_name: *const c_char, version: *const c_char) -> c_int;

  /// TclFreeObj
  pub fn TclFreeObj(obj_ptr: *mut Tcl_Obj) -> c_void;
  // Tcl_DecrRefCount (c macro) implement fake decr_ref_count in Rust
  //pub fn Tcl_DecrRefCount(obj_ptr: *mut Tcl_Obj) -> c_void;
  // Tcl_IncrRefCount (c macro) implement fake incr_ref_count in Rust
  //pub fn Tcl_IncrRefCount(obj_ptr: *mut Tcl_Obj) -> c_void;
  // Tcl_IsShared (c macro) implement fake is_shared in Rust
  //pub fn Tcl_IsShared(obj_ptr: *mut Tcl_Obj) -> bool;
  /// Tcl_GetObjResult
  pub fn Tcl_GetObjResult(interp: *mut Tcl_Interp) -> *mut Tcl_Obj;
  /// Tcl_SetObjResult
  pub fn Tcl_SetObjResult(interp: *mut Tcl_Interp, obj_ptr: *mut Tcl_Obj);
  /// Tcl_NewDoubleObj
  pub fn Tcl_NewDoubleObj(d: c_double) -> *mut Tcl_Obj;
  /// Tcl_NewWideIntObj
  pub fn Tcl_NewWideIntObj(w: c_longlong) -> *mut Tcl_Obj; // Tcl_WideInt
  /// Tcl_NewIntObj
  pub fn Tcl_NewIntObj(i: c_int) -> *mut Tcl_Obj;
  /// Tcl_NewBooleanObj
  pub fn Tcl_NewBooleanObj(b: c_int) -> *mut Tcl_Obj;
  /// Tcl_NewByteArrayObj
  pub fn Tcl_NewByteArrayObj(u: *const c_uchar, length: c_int) -> *mut Tcl_Obj;
  /// Tcl_NewStringObj
  pub fn Tcl_NewStringObj(bytes: *const c_char, length: c_int) -> *mut Tcl_Obj;

  /// Tcl_WrongNumArgs
  pub fn Tcl_WrongNumArgs(interp: *mut Tcl_Interp,
    objc: c_int, objv: *const *mut Tcl_Obj, message: *const c_char);
  /// Tcl_GetDoubleFromObj
  pub fn Tcl_GetDoubleFromObj(interp: *mut Tcl_Interp,
    obj_ptr: *mut Tcl_Obj, double_ptr: *mut c_double) -> c_int;
  /// Tcl_GetWideIntFromObj
  pub fn Tcl_GetWideIntFromObj(interp: *mut Tcl_Interp,
    obj_ptr: *mut Tcl_Obj, wide_ptr: *mut c_longlong) -> c_int; // Tcl_WideInt
  /// Tcl_GetIntFromObj
  pub fn Tcl_GetIntFromObj(interp: *mut Tcl_Interp,
    obj_ptr: *mut Tcl_Obj, int_ptr: *mut c_int) -> c_int;
  /// Tcl_GetBooleanFromObj
  pub fn Tcl_GetBooleanFromObj(interp: *mut Tcl_Interp,
    obj_ptr: *mut Tcl_Obj, int_ptr: *mut c_int) -> c_int;
  /// Tcl_GetByteArrayFromObj
  pub fn Tcl_GetByteArrayFromObj(
    obj_ptr: *mut Tcl_Obj, length_ptr: *mut c_int) -> *const c_uchar;
  /// Tcl_GetStringFromObj
  pub fn Tcl_GetStringFromObj(
    obj_ptr: *mut Tcl_Obj, length_ptr: *mut c_int) -> *const c_char;

  /// Tcl_ListObjAppendList
  pub fn Tcl_ListObjAppendList(interp: *mut Tcl_Interp,
    listPtr: *mut Tcl_Obj, elemListPtr: *mut Tcl_Obj) -> c_int;
  /// Tcl_ListObjAppendElement
  pub fn Tcl_ListObjAppendElement(interp: *mut Tcl_Interp,
    listPtr: *mut Tcl_Obj, objPtr: *mut Tcl_Obj) -> c_int;
  /// Tcl_ListObjGetElements
  pub fn Tcl_ListObjGetElements(interp: *mut Tcl_Interp, listPtr: *mut Tcl_Obj,
    objcPtr: *mut c_int, objvPtr: *mut *mut *mut Tcl_Obj) -> c_int;
  /// Tcl_ListObjIndex
  pub fn Tcl_ListObjIndex(interp: *mut Tcl_Interp, listPtr: *mut Tcl_Obj,
    index: c_int, objPtrPtr: *mut *mut Tcl_Obj) -> c_int;
  /// Tcl_NewListObj
  pub fn Tcl_NewListObj(
    objc: c_int, objv: *const *mut Tcl_Obj) -> *mut Tcl_Obj;

  /// Tcl_DictObjPut
  pub fn Tcl_DictObjPut(interp: *mut Tcl_Interp, dictPtr: *mut Tcl_Obj,
    keyPtr: *mut Tcl_Obj, valuePtr: *mut Tcl_Obj) -> c_int;
  /// Tcl_DictObjGet
  pub fn Tcl_DictObjGet(interp: *mut Tcl_Interp, dictPtr: *mut Tcl_Obj,
    keyPtr: *mut Tcl_Obj, valuePtrPtr: *mut *mut Tcl_Obj) -> c_int;
  /// Tcl_DictObjSize
  pub fn Tcl_DictObjSize(interp: *mut Tcl_Interp, dictPtr: *mut Tcl_Obj,
    sizePtr: *mut c_int) -> c_int;
  /// Tcl_DictObjFirst
  pub fn Tcl_DictObjFirst(interp: *mut Tcl_Interp, dictPtr: *mut Tcl_Obj,
    searchPtr: *mut Tcl_DictSearch,
    keyPtrPtr: *mut *mut Tcl_Obj, valuePtrPtr: *mut *mut Tcl_Obj,
    donePtr: *mut c_int) -> c_int;
  /// Tcl_DictObjNext
  pub fn Tcl_DictObjNext(searchPtr: *mut Tcl_DictSearch,
    keyPtrPtr: *mut *mut Tcl_Obj, valuePtrPtr: *mut *mut Tcl_Obj,
    donePtr: *mut c_int);
  /// Tcl_DictObjDone
  pub fn Tcl_DictObjDone(searchPtr: *mut Tcl_DictSearch);
  /// Tcl_NewDictObj
  pub fn Tcl_NewDictObj() -> *mut Tcl_Obj;

  /// Tcl_NumUtfChars: not same as strlen, default set length=-1
  pub fn Tcl_NumUtfChars(u8sz: *const c_char, length: c_int) -> c_int;
  /// Tcl_GetNameOfExecutable: must check strlen, must not free it
  ///  skip check: interp.eval_to_str("info nameofexecutable")
  ///  or native: interp.eval_to_str("file nativename [info nameofexecutable]")
  pub fn Tcl_GetNameOfExecutable() -> *const c_char;
  /// Tcl_FindExecutable
  pub fn Tcl_FindExecutable(argv0: *const c_char);

  /// Tcl_DeleteInterp
  pub fn Tcl_DeleteInterp(interp: *mut Tcl_Interp);
  /// Tcl_CreateInterp
  pub fn Tcl_CreateInterp() -> *mut Tcl_Interp;
  /// Tcl_Init
  pub fn Tcl_Init(interp: *mut Tcl_Interp) -> c_int;
  /// Tcl_EvalEx
  pub fn Tcl_EvalEx(interp: *mut Tcl_Interp, script: *const c_char,
    num_bytes: c_int, flags: c_int) -> c_int;
  /// Tcl_Eval
  pub fn Tcl_Eval(interp: *mut Tcl_Interp, script: *const c_char) -> c_int;
  // Tcl_GetStringResult: must check strlen, must not free it
  //pub fn Tcl_GetStringResult(interp: *mut Tcl_Interp) -> *const c_char;
  // Tcl_SetStringResult (not exist: must use Tcl_SetObjResult)
  //pub fn Tcl_SetStringResult(interp: *mut Tcl_Interp, s: *const c_char);
  // Tcl_SetResult (obsoleted: must use Tcl_SetObjResult)
  //pub fn Tcl_SetResult(interp: *mut Tcl_Interp,
  //  s: *const c_char, freeproc: TclFreeProc);
  /// Tk_Init
  pub fn Tk_Init(interp: *mut Tcl_Interp) -> c_int;
  /// Tk_Mainloop
  pub fn Tk_MainLoop();
}
