#include "scriptui.h"
#include "../script.h"
#include "../translation.h"
#include <QFileDialog>
#include <QMessageBox>
#include <glib.h>
#include <qpushbutton.h>
G_BEGIN_DECLS
#include <lauxlib.h>
#include <lua.h>
#include <lualib.h>
G_END_DECLS

ScriptUI::ScriptUI (QWidget *parent) : QWidget (parent)
{
  execBtn = new QPushButton (_ ("Execute Script"), this);
  connect (execBtn, &QPushButton::clicked, this, &ScriptUI::execScript);
}

ScriptUI::~ScriptUI () {}

void
ScriptUI::execScript ()
{
  auto filename = QFileDialog::getOpenFileName (this, _ ("Load File"), nullptr,
                                                _ ("Lua Script File (*.lua)"));
  if (filename.isEmpty ())
    {
      QMessageBox::warning (this, _ ("Error!"), _ ("No file selected."));
      return;
    }
  lua_State *L = luaL_newstate ();
  luaL_openlibs (L);
  dhlrc_script_load_functions (L);
  luaL_dofile (L, filename.toUtf8 ());
  lua_close (L);
}
