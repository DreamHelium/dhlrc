#ifndef SCRIPTUI_H
#define SCRIPTUI_H

#include <QWidget>
#include <qpushbutton.h>

class ScriptUI : public QWidget
{
  Q_OBJECT

public:
  ScriptUI (QWidget *parent = nullptr);
  ~ScriptUI ();

private:
  void execScript ();
  QPushButton *execBtn;

Q_SIGNALS:

private Q_SLOTS:
};

#endif /* SCRIPTUI_H */
